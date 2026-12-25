//! The language of mod files. This part only knows what is written where: lines, sections and words.
//! What they mean is up to its neighbours.
//!
//! The text stays the truth at all times. Whoever changes something changes single lines of it, so
//! everything people wrote by hand survives, comments included.

use crate::gfx::pix::{dim, mix, Mat};

/// Something wrong with a mod, in words for whoever wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Counted from 1. 0 = the mod as a whole.
    pub line: usize,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct Notes(pub Vec<Problem>);

impl Notes {
    /// Lines are counted from 0 here, like everywhere else in the program.
    pub fn add(&mut self, line: usize, text: impl Into<String>) {
        self.put(line + 1, text.into());
    }
    pub fn whole(&mut self, text: impl Into<String>) {
        self.put(0, text.into());
    }
    fn put(&mut self, line: usize, text: String) {
        let new = Problem { line, text };
        if self.0.len() < 200 && !self.0.contains(&new) {
            self.0.push(new);
        }
    }
}

/// What a section is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Item,
    Folk,
    Liquid,
    Place,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Item, Kind::Liquid, Kind::Folk, Kind::Place];
    pub fn word(self) -> &'static str {
        match self {
            Kind::Item => "item",
            Kind::Folk => "folk",
            Kind::Liquid => "liquid",
            Kind::Place => "place",
        }
    }
}

/// A line like `weight = 12`.
#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub line: usize,
    /// In small letters and with single spaces, and the way it was written.
    pub key: String,
    pub raw: String,
    pub value: String,
}

impl Set {
    /// The last word of its name as it was written: which letter, which tile, which number.
    pub fn which(&self) -> &str {
        self.raw.split_whitespace().last().unwrap_or("")
    }
}

/// `when used: explode, say "Ow"`, over as many lines as it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleText {
    pub line: usize,
    pub when: String,
    /// Line and text of everything that follows from it.
    pub steps: Vec<(usize, String)>,
    /// The line after its last one.
    pub end: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub kind: Kind,
    pub key: String,
    pub line: usize,
    /// The line after the last one that has something on it.
    pub end: usize,
    pub sets: Vec<Set>,
    /// The drawing: lines and what is on them between the bars.
    pub rows: Vec<(usize, String)>,
    pub rules: Vec<RuleText>,
}

impl Section {
    /// The line for this. If there are several, the last one counts.
    pub fn set(&self, key: &str) -> Option<&Set> {
        self.sets.iter().rev().find(|s| s.key == key)
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.set(key).map(|s| s.value.as_str())
    }
}

/// A whole file, taken apart.
#[derive(Clone, Debug, Default)]
pub struct Page {
    pub head: Vec<Set>,
    pub sections: Vec<Section>,
}

impl Page {
    pub fn head(&self, key: &str) -> &str {
        self.head.iter().rev().find(|s| s.key == key).map_or("", |s| s.value.as_str())
    }
}

/// The text of a mod, line by line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doc {
    pub lines: Vec<String>,
}

/// More lines than that are certainly something else.
const MOST: usize = 40_000;

impl Doc {
    pub fn read(text: &str) -> Doc {
        let text = text.trim_start_matches('\u{feff}');
        Doc { lines: text.lines().take(MOST).map(|l| l.trim_end().to_string()).collect() }
    }

    pub fn text(&self) -> String {
        let mut s = self.lines.join("\n");
        s.push('\n');
        s
    }

    /// Take it apart. Whatever makes no sense is noted down and left out.
    pub fn page(&self, notes: &mut Notes) -> Page {
        let mut page = Page::default();
        // How far the last rule was indented, as long as more lines can belong to it.
        let mut rule: Option<usize> = None;
        let mut lost = false;
        for (n, full) in self.lines.iter().enumerate() {
            let line = full.trim();
            let deep = full.len() - full.trim_start().len();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(row) = line.strip_prefix('|') {
                rule = None;
                let row = row.strip_suffix('|').unwrap_or(row);
                match page.sections.last_mut() {
                    Some(s) => {
                        s.rows.push((n, row.to_string()));
                        s.end = n + 1;
                    }
                    None if !lost => notes.add(n, "This drawing doesn't belong to anything. Put a line like [item my_thing] above it"),
                    None => {}
                }
                continue;
            }
            let line = bare(line).trim();
            if line.is_empty() {
                continue;
            }
            if let Some(rest) = line.strip_prefix('[') {
                rule = None;
                let Some(inner) = rest.strip_suffix(']') else {
                    notes.add(n, "There is a ] missing at the end of this line");
                    lost = true;
                    continue;
                };
                let mut w = inner.trim().splitn(2, char::is_whitespace);
                let (kind, key) = (w.next().unwrap_or("").to_lowercase(), key_of(w.next().unwrap_or("")));
                let found = Kind::ALL.into_iter().find(|k| k.word() == kind || (kind == "map" && *k == Kind::Place) || (kind == "person" && *k == Kind::Folk));
                lost = true;
                let Some(kind) = found else {
                    notes.add(n, format!("\"{kind}\" is nothing one can make. It has to be item, liquid, folk or place{}", did_you_mean(&kind, Kind::ALL.map(Kind::word))));
                    continue;
                };
                if key.is_empty() {
                    notes.add(n, format!("This needs a short name of its own, like [{} my_thing]", kind.word()));
                    continue;
                }
                if page.sections.iter().any(|s| s.kind == kind && s.key == key) {
                    notes.add(n, format!("There already is a {} called {key}. This one is left out", kind.word()));
                    continue;
                }
                lost = false;
                page.sections.push(Section { kind, key, line: n, end: n + 1, sets: vec![], rows: vec![], rules: vec![] });
                continue;
            }
            if lost {
                continue;
            }
            let first = line.split(|c: char| c.is_whitespace() || c == ':').next().unwrap_or("").to_lowercase();
            let starts = matches!(first.as_str(), "when" | "whenever" | "every" | "always");
            if let (Some(d), false, Some(s)) = (rule, starts, page.sections.last_mut()) {
                if deep > d {
                    if let Some(r) = s.rules.last_mut() {
                        r.steps.extend(split(line, &[',', ';']).into_iter().map(|t| t.trim()).filter(|t| !t.is_empty()).map(|t| (n, t.to_string())));
                        r.end = n + 1;
                        s.end = n + 1;
                    }
                    continue;
                }
            }
            rule = None;
            if starts {
                let Some(s) = page.sections.last_mut() else {
                    notes.add(n, "This rule doesn't belong to anything. Put a line like [item my_thing] above it");
                    continue;
                };
                let two = split(line, &[':']);
                if two.len() < 2 {
                    notes.add(n, "A rule needs a colon after its first part, like this: when used: explode 100");
                    continue;
                }
                let when = two[0].trim().to_string();
                let rest = &line[two[0].len() + 1..];
                let steps = split(rest, &[',', ';']).into_iter().map(|t| t.trim()).filter(|t| !t.is_empty()).map(|t| (n, t.to_string())).collect();
                s.rules.push(RuleText { line: n, when, steps, end: n + 1 });
                s.end = n + 1;
                rule = Some(deep);
                continue;
            }
            let Some((raw, value)) = line.split_once('=') else {
                notes.add(n, "This line makes no sense here. Everything is written like \"weight = 12\" or \"when used: explode 100\"");
                continue;
            };
            let raw = raw.trim().to_string();
            let set = Set { line: n, key: tidy_key(&raw), raw, value: unquote(value.trim()).to_string() };
            match page.sections.last_mut() {
                Some(s) => {
                    s.sets.push(set);
                    s.end = n + 1;
                }
                None => page.head.push(set),
            }
        }
        page
    }

    /// The same without anybody listening to complaints.
    pub fn quiet(&self) -> Page {
        self.page(&mut Notes::default())
    }

    /// Write `key = value` into a section, or into the head of the file. None takes the line out.
    pub fn set(&mut self, section: Option<usize>, key: &str, value: Option<&str>) {
        let page = self.quiet();
        let (sets, after) = match section {
            Some(i) => match page.sections.get(i) {
                Some(s) => (&s.sets, s.sets.last().map_or(s.line, |x| x.line) + 1),
                None => return,
            },
            None => (&page.head, page.head.last().map_or(0, |x| x.line + 1)),
        };
        let tidy = tidy_key(key);
        // Letters of a drawing are something else in capitals.
        let picky = tidy.starts_with("colour ") || tidy.starts_with("tile ");
        let which = key.split_whitespace().last().unwrap_or("");
        let old = sets.iter().rev().find(|s| s.key == tidy && (!picky || s.which() == which));
        let new = value.map(|v| format!("{} = {}", key.trim(), quoted(v)));
        match (old.map(|s| s.line), new) {
            (Some(n), Some(new)) => {
                let was = &self.lines[n];
                let deep = &was[..was.len() - was.trim_start().len()];
                let tail = &was[bare(was).len()..];
                self.lines[n] = if tail.is_empty() { format!("{deep}{new}") } else { format!("{deep}{new}  {tail}") };
            }
            (Some(n), None) => {
                self.lines.remove(n);
            }
            (None, Some(new)) => self.lines.insert(after.min(self.lines.len()), new),
            (None, None) => {}
        }
    }

    /// Change what one line says, and nothing else about it. None takes it out.
    pub fn put(&mut self, line: usize, value: Option<&str>) {
        let Some(was) = self.lines.get(line) else { return };
        let Some(value) = value else {
            self.lines.remove(line);
            return;
        };
        let said = bare(was);
        let Some((name, _)) = said.split_once('=') else { return };
        let tail = &was[said.len()..];
        let new = format!("{} = {}", name.trim_end(), quoted(value));
        self.lines[line] = if tail.is_empty() { new } else { format!("{new}  {}", tail.trim_start()) };
    }

    /// Add one more line of a kind there can be several of. Returns where it went.
    pub fn more(&mut self, section: usize, key: &str, value: &str) -> usize {
        let page = self.quiet();
        let Some(s) = page.sections.get(section) else { return 0 };
        let tidy = tidy_key(key);
        let word = tidy.split(' ').next().unwrap_or("");
        let last = s.sets.iter().rev().find(|x| x.key == tidy || (word != tidy && x.key.split(' ').next() == Some(word))).or(s.sets.last());
        let at = last.map_or(s.line, |x| x.line) + 1;
        self.lines.insert(at, format!("{} = {}", key.trim(), quoted(value)));
        at
    }

    /// Swap the drawing of a section for another one. No rows: take it out.
    pub fn draw(&mut self, section: usize, rows: &[String]) {
        let page = self.quiet();
        let Some(s) = page.sections.get(section) else { return };
        let at = match s.rows.first() {
            Some(&(n, _)) => n,
            None => s.sets.last().map_or(s.line, |x| x.line) + 1,
        };
        for &(n, _) in s.rows.iter().rev() {
            self.lines.remove(n);
        }
        let new = rows.iter().map(|r| format!("|{r}|"));
        self.lines.splice(at..at, new);
    }

    /// Change a rule, add one at the end of the section, or take one out with an empty text.
    pub fn rule(&mut self, section: usize, which: usize, when: &str, steps: &[String]) {
        let page = self.quiet();
        let Some(s) = page.sections.get(section) else { return };
        let range = match s.rules.get(which) {
            Some(r) => r.line..r.end,
            None => s.end..s.end,
        };
        // As far to the right as it was, or lines below it would seem to belong to it.
        let was = s.rules.get(which).map_or("", |r| self.lines[r.line].as_str());
        let deep = &was[..was.len() - was.trim_start().len()];
        let mut new = Vec::new();
        if !when.trim().is_empty() {
            new.push(format!("{deep}{}:", when.trim()));
            new.extend(steps.iter().map(|t| t.trim()).filter(|t| !t.is_empty()).map(|t| format!("{deep}    {t}")));
        }
        // Comments in the middle of a rule stay behind it.
        let kept: Vec<String> = self.lines[range.clone()].iter().filter(|l| l.trim_start().starts_with('#')).cloned().collect();
        new.extend(kept);
        self.lines.splice(range, new);
    }

    /// Start a new section at the end. Returns its number.
    pub fn add(&mut self, kind: Kind, key: &str, lines: &[String]) -> usize {
        while self.lines.last().is_some_and(|l| l.trim().is_empty()) {
            self.lines.pop();
        }
        if !self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.lines.push(format!("[{} {key}]", kind.word()));
        self.lines.extend(lines.iter().cloned());
        self.quiet().sections.len().saturating_sub(1)
    }

    /// Take a whole section out.
    pub fn cut(&mut self, section: usize) {
        let page = self.quiet();
        let Some(s) = page.sections.get(section) else { return };
        self.lines.drain(s.line..s.end);
        while s.line > 0 && s.line < self.lines.len() && self.lines[s.line].trim().is_empty() && self.lines[s.line - 1].trim().is_empty() {
            self.lines.remove(s.line);
        }
    }

    /// Everything that is written about one thing, without its first line.
    pub fn body(&self, section: usize) -> Vec<String> {
        let page = self.quiet();
        page.sections.get(section).map_or(vec![], |s| self.lines[s.line + 1..s.end].to_vec())
    }
}

/// A line without the comment at its end. A # counts as a colour if six digits follow, and as nothing
/// special between quotes.
pub fn bare(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted => {
                let hex = line[i + 1..].bytes().take_while(u8::is_ascii_hexdigit).count();
                let more = line[i + 1 + hex..].chars().next().is_some_and(char::is_alphanumeric);
                if hex != 6 || more {
                    return line[..i].trim_end();
                }
            }
            _ => {}
        }
    }
    line
}

/// Split at any of these, but not between quotes.
pub fn split<'a>(s: &'a str, at: &[char]) -> Vec<&'a str> {
    let mut quoted = false;
    s.split(|c: char| {
        quoted ^= c == '"';
        !quoted && at.contains(&c)
    })
    .collect()
}

fn unquote(s: &str) -> &str {
    s.strip_prefix('"').and_then(|t| t.strip_suffix('"')).filter(|t| !t.contains('"')).unwrap_or(s)
}

/// Put quotes around a text if it would be read as something else without.
fn quoted(s: &str) -> String {
    let s = s.replace(['\n', '\r'], " ");
    if bare(&s) != s || s.trim() != s || unquote(&s) != s { format!("\"{}\"", s.replace('"', "'")) } else { s }
}

/// The name of a line, however people write it.
fn tidy_key(raw: &str) -> String {
    let all: Vec<String> = raw.to_lowercase().split_whitespace().map(|w| if w == "color" { "colour".into() } else { w.replace("color", "colour") }).collect();
    all.join(" ")
}

/// The short name of a thing: small letters, digits, _ and -.
pub fn key_of(s: &str) -> String {
    let mut t: String = s.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).take(40).collect();
    while t.ends_with('_') {
        t.pop();
    }
    t.trim_start_matches('_').to_string()
}

pub fn yes(s: &str) -> Option<bool> {
    match s.trim().to_lowercase().as_str() {
        "yes" | "true" | "on" | "1" | "y" => Some(true),
        "no" | "false" | "off" | "0" | "n" | "none" => Some(false),
        _ => None,
    }
}

/// Said after a number, and good for nothing but reading it more easily.
const UNITS: [&str; 25] = [
    "%", "s", "sec", "second", "seconds", "px", "pixel", "pixels", "kg", "kilos", "°", "°c", "c", "degree", "degrees", "x", "times", "drop", "drops", "percent", "beads", "turns", "points", "point", "o'clock",
];

pub fn number(s: &str) -> Option<f32> {
    let s = s.trim();
    let n = s.bytes().enumerate().take_while(|&(i, c)| c.is_ascii_digit() || c == b'.' || (i == 0 && (c == b'-' || c == b'+'))).count();
    let unit = s[n..].trim().to_lowercase();
    if !unit.is_empty() && !UNITS.contains(&unit.as_str()) {
        return None;
    }
    s[..n].parse::<f32>().ok().filter(|x| x.is_finite() && x.abs() < 1e7)
}

/// The words of a line, one after the other.
#[derive(Clone, Debug)]
pub struct Words {
    all: Vec<(String, bool)>,
    at: usize,
}

impl Words {
    pub fn of(s: &str) -> Words {
        let mut all = Vec::new();
        for (i, part) in s.split('"').enumerate() {
            if i % 2 == 1 {
                all.push((part.to_string(), true));
            } else {
                all.extend(part.split_whitespace().map(|w| (w.to_string(), false)));
            }
        }
        Words { all, at: 0 }
    }
    pub fn done(&self) -> bool {
        self.at >= self.all.len()
    }
    pub fn peek(&self) -> &str {
        self.all.get(self.at).map_or("", |w| w.0.as_str())
    }
    /// Everything that is left.
    pub fn rest(&self) -> String {
        let v: Vec<&str> = self.all[self.at.min(self.all.len())..].iter().map(|w| w.0.as_str()).collect();
        v.join(" ")
    }
    pub fn skip(&mut self) {
        self.at += 1;
    }
    /// Take the next word if it is a number, together with its unit.
    pub fn number(&mut self) -> Option<f32> {
        let (w, quoted) = self.all.get(self.at)?;
        let x = number(w).filter(|_| !quoted)?;
        self.at += 1;
        if self.all.get(self.at).is_some_and(|(w, q)| !q && UNITS.contains(&w.to_lowercase().as_str())) {
            self.at += 1;
        }
        Some(x)
    }
    /// Take these words if they come next.
    pub fn eat(&mut self, phrase: &str) -> bool {
        let n = phrase.split_whitespace().count();
        let same = phrase.split_whitespace().enumerate().all(|(i, p)| self.all.get(self.at + i).is_some_and(|(w, q)| !q && w.to_lowercase() == p));
        if same {
            self.at += n;
        }
        same
    }
    pub fn eat_any(&mut self, phrases: &[&str]) -> bool {
        phrases.iter().any(|p| self.eat(p))
    }
    /// The longest run of words that means something to somebody.
    pub fn take<T>(&mut self, f: impl Fn(&str) -> Option<T>) -> Option<T> {
        for n in (1..=4usize.min(self.all.len().saturating_sub(self.at))).rev() {
            let all: Vec<&str> = self.all[self.at..self.at + n].iter().map(|w| w.0.as_str()).collect();
            if let Some(x) = f(&all.join(" ")) {
                self.at += n;
                return Some(x);
            }
        }
        None
    }
    /// Everything up to the next number, like the name of a file.
    pub fn text_until_number(&mut self) -> String {
        let from = self.at.min(self.all.len());
        while self.at < self.all.len() && (self.all[self.at].1 || number(&self.all[self.at].0).is_none()) {
            self.at += 1;
        }
        let v: Vec<&str> = self.all[from..self.at.max(from)].iter().map(|w| w.0.as_str()).collect();
        v.join(" ")
    }
    /// A text in quotes, or whatever is left.
    pub fn text(&mut self) -> String {
        match self.all.get(self.at) {
            Some((w, true)) => {
                self.at += 1;
                w.clone()
            }
            _ => {
                let t = self.rest();
                self.at = self.all.len();
                t
            }
        }
    }
}

/// How many letters one has to change, or swap with the next one, to get from one word to the other.
fn far(a: &str, b: &str) -> usize {
    let [a, b]: [Vec<char>; 2] = [a, b].map(|s| s.chars().take(40).collect());
    let mut rows: Vec<Vec<usize>> = vec![(0..=b.len()).collect()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let mut d = (rows[i - 1][j - 1] + (a[i - 1] != b[j - 1]) as usize).min(row[j - 1] + 1).min(rows[i - 1][j] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(rows[i - 2][j - 2] + 1);
            }
            row.push(d);
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}

/// ". Did you mean ...?" if one of these looks a lot like it.
pub fn did_you_mean<'a>(word: &str, all: impl IntoIterator<Item = &'a str>) -> String {
    let word = word.to_lowercase();
    if word.is_empty() {
        return String::new();
    }
    let all: Vec<&str> = all.into_iter().filter(|a| !a.is_empty()).collect();
    let best = all.iter().map(|a| (far(&word, &a.to_lowercase()), a)).min_by_key(|&(d, a)| (d, a.len()));
    if let Some((d, a)) = best {
        if d <= (word.chars().count() / 3).max(1) {
            return format!(". Did you mean \"{a}\"?");
        }
    }
    // Or this is only a part of the name, like "lamp" of "street lamp".
    let mut part: Vec<&str> = all.into_iter().filter(|a| a.to_lowercase().split(['_', ' ']).any(|p| p == word)).collect();
    part.dedup();
    part.truncate(4);
    match part.split_last() {
        None => String::new(),
        Some((a, [])) => format!(". Did you mean \"{a}\"?"),
        Some((a, more)) => format!(". Did you mean \"{}\" or \"{a}\"?", more.join("\", \"")),
    }
}

/// What people also call something, and the name it has here.
pub fn also(word: &str, table: &[(&str, &'static str)]) -> Option<&'static str> {
    let word = word.trim();
    table.iter().find(|t| t.0.split(' ').any(|w| w.eq_ignore_ascii_case(word))).map(|t| t.1)
}

/// Colours one can call by name.
pub const COLOURS: [(&str, u32); 54] = [
    ("black", 0x1a1423),
    ("white", 0xf4f1e4),
    ("grey", 0x8b8a93),
    ("gray", 0x8b8a93),
    ("silver", 0xc4c8d2),
    ("charcoal", 0x2b2d3d),
    ("slate", 0x474c60),
    ("red", 0xd9413f),
    ("crimson", 0x8a2a2e),
    ("maroon", 0x5c1f2e),
    ("ruby", 0xc22348),
    ("coral", 0xff8266),
    ("peach", 0xffc49a),
    ("rust", 0xb0451a),
    ("orange", 0xf59038),
    ("amber", 0xffb545),
    ("yellow", 0xffd84a),
    ("lemon", 0xfff07a),
    ("gold", 0xe4b955),
    ("brass", 0xbf8b34),
    ("bronze", 0x9a6a34),
    ("copper", 0xc07a4a),
    ("lime", 0xa8e05a),
    ("green", 0x4a9a3f),
    ("grass", 0x74a748),
    ("leaf", 0x4a7f3b),
    ("olive", 0x7c7836),
    ("mint", 0x9fe0b8),
    ("emerald", 0x23a36c),
    ("teal", 0x34807d),
    ("cyan", 0x6fe0e8),
    ("turquoise", 0x4cc4b8),
    ("sky", 0x6fa8dc),
    ("blue", 0x4a6cb8),
    ("navy", 0x232a57),
    ("indigo", 0x3d3a8c),
    ("water", 0x3f86b8),
    ("purple", 0x7a4fa0),
    ("violet", 0x8f5ad0),
    ("plum", 0x634a7e),
    ("lilac", 0xb79acb),
    ("lavender", 0xc9b0f4),
    ("magenta", 0xd84a9a),
    ("pink", 0xf07c8c),
    ("rose", 0xf5a0a8),
    ("skin", 0xf0b890),
    ("brown", 0x6f4a35),
    ("tan", 0xcf9a58),
    ("beige", 0xe8d8b0),
    ("khaki", 0xb8a878),
    ("cream", 0xffe8c2),
    ("sand", 0xe0c06e),
    ("lava", 0xff7a1e),
    ("ink", 0x1a1423),
];

/// What things can be made of, and the colour one expects it to have.
pub const MATERIALS: [(&str, Mat, u32); 33] = [
    ("wood", Mat::Wood, 0xb98556),
    ("metal", Mat::Metal, 0x9aa1b3),
    ("steel", Mat::Metal, 0x9aa1b3),
    ("iron", Mat::Metal, 0x646979),
    ("solid iron", Mat::Heavy, 0x454858),
    ("lead", Mat::Heavy, 0x454858),
    ("heavy", Mat::Heavy, 0x454858),
    ("stone", Mat::Stone, 0x95929a),
    ("rock", Mat::Stone, 0x716f79),
    ("brick", Mat::Stone, 0x9c4636),
    ("concrete", Mat::Stone, 0x9a979c),
    ("glass", Mat::Glass, 0xb5e0dc),
    ("rubber", Mat::Rubber, 0x373642),
    ("plastic", Mat::Rubber, 0xdd5c48),
    ("cloth", Mat::Cloth, 0xb6ab8c),
    ("fabric", Mat::Cloth, 0xb6ab8c),
    ("wool", Mat::Cloth, 0xd6cdae),
    ("leather", Mat::Cloth, 0x6f4a35),
    ("ice", Mat::Ice, 0xc4e8f4),
    ("paper", Mat::Paper, 0xf2deb7),
    ("cardboard", Mat::Paper, 0xc6a274),
    ("powder", Mat::Powder, 0x4f4e5c),
    ("gunpowder", Mat::Powder, 0x37353f),
    ("coal", Mat::Char, 0x25242e),
    ("char", Mat::Char, 0x25242e),
    ("straw", Mat::Straw, 0xe0c06e),
    ("hay", Mat::Straw, 0xe0c06e),
    ("rind", Mat::Rind, 0xdd6a22),
    ("peel", Mat::Rind, 0xdd6a22),
    ("pulp", Mat::Flesh, 0xf5a637),
    ("flesh", Mat::Flesh, 0xf5a637),
    ("vine core", Mat::Core, 0x57863f),
    ("core", Mat::Core, 0x57863f),
];

/// A colour as `#rrggbb` or by its name, also "dark ..." and "light ...".
pub fn colour(s: &str) -> Option<u32> {
    let s = s.trim().to_lowercase();
    if let Some(h) = s.strip_prefix('#') {
        return (h.len() == 6 && h.bytes().all(|c| c.is_ascii_hexdigit())).then(|| u32::from_str_radix(h, 16).ok()).flatten();
    }
    let named = |s: &str| COLOURS.iter().find(|c| c.0 == s).map(|c| c.1).or_else(|| MATERIALS.iter().find(|m| m.0 == s).map(|m| m.2));
    if let Some(t) = s.strip_prefix("dark ") {
        return named(t).map(|c| dim(c, 0.6) & 0xff_ffff);
    }
    if let Some(t) = s.strip_prefix("light ").or_else(|| s.strip_prefix("pale ")) {
        return named(t).map(|c| mix(c, 0xffffff, 0.45) & 0xff_ffff);
    }
    named(&s)
}

/// A material by its name.
pub fn material(s: &str) -> Option<Mat> {
    let s = s.trim().to_lowercase();
    MATERIALS.iter().find(|m| m.0 == s).map(|m| m.1)
}

/// The name to use for a material when a file is written.
pub fn material_name(m: Mat) -> &'static str {
    match m {
        Mat::Heavy => "solid iron",
        Mat::Core => "vine core",
        _ => MATERIALS.iter().find(|x| x.1 == m).map_or("wood", |x| x.0),
    }
}

/// How some paint looks and what it is made of: `dark red metal glow 50`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Paint {
    pub colour: Option<u32>,
    pub mat: Option<Mat>,
    /// 0 to 255.
    pub glow: u32,
}

impl Paint {
    pub fn read(s: &str) -> Result<Paint, String> {
        let mut p = Paint::default();
        let mut w = Words::of(s);
        // The colour a material usually has, in case nobody says another one.
        let mut usual = None;
        while !w.done() {
            if w.eat_any(&["glow", "glowing", "glows", "shines"]) {
                p.glow = (w.number().unwrap_or(100.0).clamp(0.0, 100.0) * 2.55) as u32;
            } else if let Some(m) = w.take(material) {
                p.mat = Some(m);
            } else if let Some(c) = w.take(colour) {
                p.colour = Some(c);
            } else if !w.eat_any(&["made of", "of", "and", "it"]) {
                let all = COLOURS.iter().map(|c| c.0).chain(MATERIALS.iter().map(|m| m.0)).chain(["glow"]);
                return Err(format!("\"{}\" is neither a colour nor a material{}", w.peek(), did_you_mean(w.peek(), all)));
            }
            if usual.is_none() {
                let mut again = Words::of(s);
                usual = again.take(|t| MATERIALS.iter().find(|m| m.0 == t.to_lowercase()).map(|m| m.2));
            }
        }
        p.colour = p.colour.or(usual);
        Ok(p)
    }

    pub fn write(&self) -> String {
        let mut s = String::new();
        if let Some(c) = self.colour {
            s += &format!("#{:06x}", c & 0xff_ffff);
        }
        if let Some(m) = self.mat {
            s += if s.is_empty() { "" } else { " " };
            s += material_name(m);
        }
        if self.glow > 0 {
            s += &format!(" glow {}", (self.glow as f32 / 2.55).round() as u32);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\u{feff}# my mod\r\nname = Pack #1 of many\r\nauthor = \"Sam #1\"\r\n\r\n[item Big Hammer]\r\nname = Big Hammer   # really big\r\nmade of = metal\r\nColor a = #ff0044 wood\r\nColor A = red\r\n|..aA|\r\n|a|.|\r\n  when used: explode 100, say \"one, two: # three\"\r\n      shake 3; push up 200\r\n  weight = 12\r\n\r\n[liquid goo]\r\ncolour = green\r\n";

    #[test]
    fn a_file_comes_apart_where_it_should() {
        let mut notes = Notes::default();
        let p = Doc::read(SAMPLE).page(&mut notes);
        assert!(notes.0.is_empty(), "{notes:?}");
        assert_eq!((p.head("name"), p.head("author"), p.head("about")), ("Pack", "Sam #1", ""));
        let s = &p.sections[0];
        assert_eq!((s.kind, s.key.as_str(), s.line), (Kind::Item, "big_hammer", 4));
        assert_eq!((s.get("name"), s.get("weight"), s.get("nothing")), (Some("Big Hammer"), Some("12"), None));
        assert_eq!(s.sets.iter().filter(|x| x.key == "colour a").map(|x| (x.which(), x.value.as_str())).collect::<Vec<_>>(), [("a", "#ff0044 wood"), ("A", "red")]);
        assert_eq!(s.rows.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(), ["..aA", "a|."]);
        let steps: Vec<_> = s.rules[0].steps.iter().map(|x| (x.0, x.1.as_str())).collect();
        assert_eq!((s.rules[0].when.as_str(), steps), ("when used", vec![(11, "explode 100"), (11, "say \"one, two: # three\""), (12, "shake 3"), (12, "push up 200")]));
        assert_eq!((p.sections[1].kind, p.sections[1].get("colour")), (Kind::Liquid, Some("green")));
    }

    #[test]
    fn mistakes_are_pointed_out_with_their_line() {
        let of = |s: &str| {
            let mut n = Notes::default();
            Doc::read(s).page(&mut n);
            n.0.into_iter().map(|p| (p.line, p.text)).collect::<Vec<_>>()
        };
        let one = |s: &str, line: usize, part: &str| {
            let all = of(s);
            assert!(all.len() == 1 && all[0].0 == line && all[0].1.contains(part), "{s:?}: {all:?}");
        };
        one("[item x\nname = 3", 1, "]");
        one("[itm x]\nname = 3\nwhen used: explode", 1, "Did you mean \"item\"");
        one("[item]", 1, "name of its own");
        one("[item a]\n[item b]\n[item a]\nname = c", 3, "already");
        one("[item a]\nhello there", 2, "makes no sense");
        one("[item a]\nwhen used explode", 2, "colon");
        one("|..|", 1, "[item");
        one("when used: explode", 1, "[item");
        assert!(of("# nothing\n\n[item a]\n// = 3\nalways: smoke").is_empty());
    }

    #[test]
    fn changes_leave_everything_else_alone() {
        let mut d = Doc::read(SAMPLE);
        let n = d.lines.len();
        d.set(Some(0), "weight", Some("40"));
        d.set(Some(0), "name", Some("Hammer #2"));
        d.set(Some(0), "colour A", Some("blue"));
        d.set(Some(0), "friction", Some("0.5"));
        d.set(None, "about", Some("Things"));
        assert_eq!(d.lines.len(), n + 2);
        assert_eq!(d.lines[0], "# my mod");
        let p = d.quiet();
        let s = &p.sections[0];
        assert_eq!((s.get("weight"), s.get("name"), s.get("friction"), p.head("about")), (Some("40"), Some("Hammer #2"), Some("0.5"), "Things"));
        assert!(d.lines.iter().any(|l| l.ends_with("# really big")) && d.lines.iter().any(|l| l.starts_with("  weight")));
        let of = |c: &str| s.sets.iter().find(|x| x.key == "colour a" && x.which() == c).unwrap().value.clone();
        assert_eq!((of("a").as_str(), of("A").as_str()), ("#ff0044 wood", "blue"));
        let line = s.set("weight").unwrap().line;
        d.put(line, Some("7 kg"));
        let line = s.set("name").unwrap().line;
        d.put(line, Some("A = b "));
        assert_eq!(d.quiet().sections[0].get("name"), Some("A = b "));
        assert!(d.lines.iter().any(|l| l == "  weight = 7 kg") && d.lines[line].ends_with("# really big"));
        d.put(line, Some("Hammer"));
        let a = d.more(0, "part", "bell 1 2 rope");
        let b = d.more(0, "colour z", "red");
        assert_eq!(d.more(0, "part", "duck 3 4 weld"), if b < a { a + 2 } else { a + 1 });
        assert_eq!(d.quiet().sections[0].sets.iter().filter(|x| x.key == "part").count(), 2);
        assert_eq!(d.quiet().sections[0].get("colour z"), Some("red"));
        d.set(Some(0), "part", None);
        d.set(Some(0), "part", None);
        d.set(Some(0), "weight", Some("40"));
        d.set(Some(0), "friction", None);
        d.draw(0, &["xx".into(), "yy".into(), "zz".into()]);
        d.rule(0, 0, "when shot", &["break".into(), " ".into()]);
        d.rule(0, 9, "every 2", &["smoke".into()]);
        let p = d.quiet();
        let s = &p.sections[0];
        assert_eq!(s.rows.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(), ["xx", "yy", "zz"]);
        assert_eq!(s.rules.iter().map(|r| (r.when.as_str(), r.steps.len())).collect::<Vec<_>>(), [("when shot", 1), ("every 2", 1)]);
        assert_eq!((s.get("weight"), s.get("friction"), p.sections.len()), (Some("40"), None, 2));
        d.rule(0, 0, "", &[]);
        d.draw(0, &[]);
        assert_eq!(d.quiet().sections[0].rules.len(), 1);
        assert!(d.quiet().sections[0].rows.is_empty());
        assert_eq!(d.add(Kind::Place, "home", &["size = 3 4".into()]), 2);
        assert_eq!(d.body(2), ["size = 3 4"]);
        d.cut(0);
        let p = d.quiet();
        assert_eq!(p.sections.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(), ["goo", "home"]);
        assert_eq!(d, Doc::read(&d.text()));
    }

    #[test]
    fn words_and_numbers() {
        assert_eq!([number("12"), number("-1.5 kg"), number("30%"), number("20°C"), number("a12"), number("1e9"), number(""), number("."), number("3 apples")], [Some(12.0), Some(-1.5), Some(30.0), Some(20.0), None, None, None, None, None]);
        let mut w = Words::of("Spawn rubber duck 3 times \"hello  there\" up");
        assert!(w.eat("spawn") && !w.eat("rubber ball"));
        assert_eq!(w.take(|s| (s == "rubber duck").then_some(7)), Some(7));
        assert_eq!((w.number(), w.number(), w.text()), (Some(3.0), None, "hello  there".to_string()));
        assert_eq!((w.rest(), w.done()), ("up".to_string(), false));
        assert_eq!(did_you_mean("explod", ["explode", "expand"]), ". Did you mean \"explode\"?");
        assert_eq!(did_you_mean("dukc", ["ducks", "duck", "dunk"]), ". Did you mean \"duck\"?");
        assert_eq!(did_you_mean("banana", ["explode", "expand"]), "");
    }

    #[test]
    fn paint_by_words() {
        let p = |s: &str| Paint::read(s).unwrap();
        assert_eq!(p("#102030"), Paint { colour: Some(0x102030), mat: None, glow: 0 });
        assert_eq!(p("Red Metal glow"), Paint { colour: Some(0xd9413f), mat: Some(Mat::Metal), glow: 255 });
        assert_eq!(p("solid iron"), Paint { colour: Some(0x454858), mat: Some(Mat::Heavy), glow: 0 });
        assert_eq!((p("wood blue glow 20%").colour, p("wood blue glow 20%").glow), (Some(0x4a6cb8), 51));
        assert!(p("dark green").colour.unwrap() < 0x4a9a3f && p("light green").colour.unwrap() > 0x4a9a3f);
        assert!(Paint::read("purpel").unwrap_err().contains("purple"));
        for m in Mat::ALL.into_iter().skip(1) {
            let q = Paint { colour: Some(0xabcdef), mat: Some(m), glow: 102 };
            assert_eq!(p(&q.write()), q);
        }
    }
}
