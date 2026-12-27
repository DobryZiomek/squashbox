//! The lists in MODDING.md. They come from the same tables that mods are read with, so whatever the
//! guide says is what the game understands. `squashbox --guide MODDING.md` writes them into the file.

use super::chooser;
use super::sheets;
use crate::game::catalog::{self, Act, Cat};
use crate::game::liquid::BASE;
use crate::mods::item::{title_of, usual_letter};
use crate::mods::rules::{ACTIONS, BREWS, EVENTS, TESTS};
use crate::mods::text::{Kind, COLOURS, MATERIALS};
use crate::mods::place;
use std::fmt::Write;

/// The guide to making mods. It lies next to the program, and in the folder with the player's mods.
pub const GUIDE: &str = include_str!("../../../MODDING.md");

/// What it is called in the folder with the mods.
pub const FILE: &str = "How to make mods.txt";
const NOTE: &str = "(The game writes this file. Keep notes of your own in another one.)";

/// The guide as a plain text, to go along with the program.
pub fn plain() -> String {
    text("")
}

/// The same for the folder with the mods, where the game keeps it up to date.
pub fn kept() -> String {
    text(NOTE)
}

fn text(note: &str) -> String {
    let mut s = String::new();
    let mut gap = false;
    for (n, l) in GUIDE.lines().enumerate().filter(|l| !l.1.starts_with("<!--")) {
        if l.is_empty() {
            gap = n > 0;
            continue;
        }
        if gap {
            s.push('\n');
        }
        gap = false;
        s.push_str(l);
        s.push('\n');
        if n == 0 && !note.is_empty() {
            s.push_str(note);
            s.push('\n');
        }
    }
    s
}

/// May the guide be written over this? Only over an older one, not over what somebody put there.
pub fn older(text: &str) -> bool {
    text.lines().nth(1) == Some(NOTE) && text != kept()
}

/// How long a line gets.
const WIDE: usize = 100;
const BEGIN: &str = "<!-- list: ";
const END: &str = "<!-- end of list -->";

/// Break a text into lines, but nothing that stands between `backticks`.
fn wrap(out: &mut String, first: &str, rest: &str, text: &str) {
    let mut words: Vec<String> = Vec::new();
    let mut inside = false;
    for w in text.split(' ') {
        match words.last_mut() {
            Some(last) if inside => write!(last, " {w}").unwrap(),
            _ => words.push(w.to_string()),
        }
        inside ^= w.matches('`').count() % 2 == 1;
    }
    let mut line = first.to_string();
    let mut empty = true;
    for w in words {
        if !empty && line.chars().count() + 1 + w.chars().count() > WIDE {
            out.push_str(&line);
            out.push('\n');
            line = rest.to_string();
            empty = true;
        }
        if !empty {
            line.push(' ');
        }
        line.push_str(&w);
        empty = false;
    }
    out.push_str(&line);
    out.push('\n');
}

fn point(out: &mut String, text: &str) {
    wrap(out, "- ", "  ", text);
}

fn points(all: &[(&str, &str)]) -> String {
    let mut s = String::new();
    all.iter().for_each(|(what, about)| point(&mut s, &format!("`{what}`: {about}")));
    s
}

/// Names one after the other.
fn names<S: AsRef<str>>(all: impl IntoIterator<Item = S>) -> String {
    let all: Vec<String> = all.into_iter().map(|s| format!("`{}`", s.as_ref())).collect();
    let mut s = String::new();
    wrap(&mut s, "", "", &all.join(", "));
    s
}

/// Everything one can write below a line in square brackets.
fn lines(kind: Option<Kind>) -> String {
    let all = sheets::fields(kind);
    let one = |out: &mut String, key: &str| {
        let Some((_, about, example)) = all.iter().find(|f| f.0 == key) else { return };
        let line = match key {
            "number" => format!("number lives = {example}"),
            "colour" if kind == Some(Kind::Item) => format!("colour a = {example}"),
            "tile" => format!("tile x = {example}"),
            _ => format!("{key} = {example}"),
        };
        // Some of them show their example a second time.
        let about = about.strip_suffix(&line).map_or(about.to_string(), |a| format!("{}.", a.trim_end().trim_end_matches(':')));
        point(out, &format!("`{line}`: {about}"));
    };
    let mut s = String::new();
    let groups = sheets::groups(kind);
    for (title, keys) in groups {
        if groups.len() > 1 {
            write!(s, "\n**{title}**\n\n").unwrap();
        }
        // Power is one line for guns and bombs.
        keys.iter().filter(|k| !(*title == "Explodes" && **k == "power")).for_each(|k| one(&mut s, k));
    }
    let rest: Vec<_> = all.iter().filter(|f| !groups.iter().any(|g| g.1.contains(&f.0))).collect();
    if !rest.is_empty() {
        s.push_str("\n**For drawings**\n\n");
        rest.iter().for_each(|f| one(&mut s, f.0));
    }
    s.trim_start_matches('\n').to_string()
}

/// All things of the game, shelf by shelf.
fn items() -> String {
    let mut s = String::new();
    for cat in Cat::SHOWN.into_iter().chain([Cat::Hidden]) {
        let here: Vec<String> = (catalog::base().iter().filter(|i| i.cat == cat && !matches!(i.act, Act::Folk(_) | Act::Liquid(_) | Act::Plant(_))))
            .map(|i| if title_of(i.key).eq_ignore_ascii_case(i.name) { format!("`{}`", i.key) } else { format!("`{}` ({})", i.key, i.name) })
            .collect();
        if !here.is_empty() {
            let title = if cat == Cat::Hidden { "Not on any shelf" } else { cat.name() };
            point(&mut s, &format!("**{title}:** {}", here.join(", ")));
        }
    }
    s
}

fn named(all: impl Iterator<Item = (&'static str, &'static str)>) -> String {
    let all: Vec<String> = all.map(|(key, name)| if title_of(key).eq_ignore_ascii_case(name) { format!("`{key}`") } else { format!("`{key}` ({name})") }).collect();
    let mut s = String::new();
    wrap(&mut s, "", "", &all.join(", "));
    s
}

fn materials() -> String {
    let mut s = String::new();
    for c in chooser::materials() {
        let m = crate::mods::text::material(&c.value);
        let others: Vec<String> = MATERIALS.iter().filter(|x| Some(x.1) == m && x.0 != c.value).map(|x| format!("`{}`", x.0)).collect();
        let also = if others.is_empty() { String::new() } else { format!(" Also {}.", others.join(", ")) };
        point(&mut s, &format!("`{}`: {}{also}", c.value, c.note));
    }
    s
}

fn sounds() -> String {
    let mut s = String::new();
    for (title, once) in [("Once", true), ("On and on", false)] {
        let all: Vec<String> = chooser::sounds(once, !once).into_iter().filter(|c| !c.value.is_empty()).map(|c| format!("`{}`", c.value)).collect();
        point(&mut s, &format!("**{title}:** {}", all.join(", ")));
    }
    s
}

fn letters() -> String {
    let all: Vec<String> = ('a'..='z')
        .filter_map(|l| {
            let p = usual_letter(l)?;
            let name = COLOURS.iter().find(|c| Some(c.1) == p.colour).map(|c| c.0);
            Some(format!("`{l}` {}", name.or_else(|| MATERIALS.iter().find(|m| Some(m.2) == p.colour).map(|m| m.0))?))
        })
        .collect();
    let mut s = String::new();
    wrap(&mut s, "", "", &all.join(", "));
    s
}

/// Every list the guide can have, by name.
pub fn lists() -> Vec<(&'static str, String)> {
    let plain: Vec<_> = BREWS.iter().map(|b| (b.0, b.2)).collect();
    vec![
        ("lines of a mod", lines(None)),
        ("lines of items", lines(Some(Kind::Item))),
        ("lines of liquids", lines(Some(Kind::Liquid))),
        ("lines of folk", lines(Some(Kind::Folk))),
        ("lines of places", lines(Some(Kind::Place))),
        ("events", points(EVENTS)),
        ("steps", points(ACTIONS)),
        ("conditions", points(TESTS)),
        ("letters", letters()),
        ("colours", names(COLOURS.iter().map(|c| c.0))),
        ("materials", materials()),
        ("shelves", points(sheets::SHELVES)),
        ("guns", points(sheets::GUNS)),
        ("bombs", points(sheets::BOMBS)),
        ("wheels", points(sheets::WHEELS)),
        ("potions", points(&plain)),
        ("sounds", sounds()),
        ("patterns", points(sheets::PATTERNS)),
        ("letters of maps", names(place::USUAL.iter().map(|(c, what)| format!("{c} {what}")))),
        ("grounds", names(chooser::grounds().iter().map(|c| &c.value))),
        ("skies", names(chooser::skies().iter().map(|c| &c.value))),
        ("weather", points(sheets::WEATHERS)),
        ("walls", names(sheets::WALLS.iter().map(|w| w.0))),
        ("decorations", names(chooser::decors().iter().filter(|c| !c.value.is_empty()).map(|c| &c.value))),
        ("items", items()),
        ("liquids", named(BASE.iter().map(|l| (l.key, l.name)))),
        ("folk", named(crate::art::folk::SPECIES.iter().map(|s| (s.key, s.name)))),
    ]
}

/// The guide with all its lists the way they have to be. An error says which of them is missing.
pub fn fresh(text: &str) -> Result<String, String> {
    let all = lists();
    let mut used = Vec::new();
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find(BEGIN) {
        let (before, after) = rest.split_at(i);
        let line = after.lines().next().unwrap_or("");
        let name = line[BEGIN.len()..].trim_end().trim_end_matches("-->").trim();
        let (_, list) = all.iter().find(|l| l.0 == name).ok_or(format!("There is no list called {name}"))?;
        let end = after.find(END).ok_or(format!("The list {name} never ends"))?;
        write!(out, "{before}{line}\n\n{}\n{END}", list.trim_end().to_string() + "\n").unwrap();
        used.push(name);
        rest = &after[end + END.len()..];
    }
    out.push_str(rest);
    match all.iter().find(|l| !used.contains(&l.0)) {
        Some(l) => Err(format!("The list {} is not in the guide", l.0)),
        None => Ok(out),
    }
}
