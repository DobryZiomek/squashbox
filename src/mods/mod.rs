//! What players make themselves.
//!
//! A mod is a folder, or a zip file, with a `mod.txt` in it and maybe a few pictures. The text says
//! what there is: items, liquids, folk and places. Nothing in a mod is a program. It is only read and
//! looked at, so the worst a broken or a nasty one can do is to look silly.
//!
//! [`text`] knows the language, [`rules`] what things do by themselves, and there is one part for
//! every kind of thing. Here everything gets its name and is handed to the game.

pub mod folk;
pub mod item;
pub mod liquid;
pub mod place;
pub mod rules;
pub mod text;

use crate::art::folk::SPECIES;
use crate::game::catalog::{self, Act, Cat, Extra, Item, Kin, Pack};
use crate::game::liquid::{Liquid, BASE};
use crate::game::maps::{self, Map, Place};
use crate::gfx::pix::Sprite;
use crate::zip::{unzip, zip, Files};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use text::*;

/// The examples that come with the game. They lie in the folder `mods` of its source.
macro_rules! examples {
    ($($id:literal { $($file:literal)+ })*) => {
        &[$(($id, &[$(($file, include_bytes!(concat!("../../mods/", $id, "/", $file)))),+])),*]
    };
}
type Packed = (&'static str, &'static [(&'static str, &'static [u8])]);
static EXAMPLES: &[Packed] = examples! {
    "Kitchen Chaos" { "mod.txt" "gingerbread.png" }
    "Mad Lab" { "mod.txt" "vat.png" }
    "Sky Harbour" { "mod.txt" "airship.png" "cloud.png" "sign.png" }
};

/// Where a mod lies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Home {
    /// Inside of the program.
    Game,
    /// Next to the program, or in a zip file. To change it, one needs a copy.
    Near,
    /// In a folder of its own among the player's things.
    Mine,
}

#[derive(Clone, Debug)]
pub struct Mod {
    /// The name of its folder, and the first half of all its keys.
    pub id: String,
    pub home: Home,
    /// Its folder or zip file, if it has one.
    pub at: Option<PathBuf>,
    /// It lies among the player's things, so they can throw it away.
    pub mine: bool,
    pub on: bool,
    pub doc: Doc,
    /// Everything else that came with it.
    pub files: Arc<Files>,
    pub problems: Vec<Problem>,
    /// What its sections turned into, in their order: the keys the game knows them by. Empty for
    /// those that didn't work.
    pub keys: Vec<&'static str>,
}

/// Files a mod can bring along.
const KINDS: [&str; 4] = ["txt", "png", "sqsh", "sqkp"];
const FILES: usize = 500;
pub const BYTES: usize = 48 << 20;

/// Files worth keeping. Their names come from strangers and are used to write them somewhere else, so
/// they must not lead out of the folder on any system.
fn wanted(name: &str) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    // Windows keeps a few names for itself, with any ending.
    let taken = |p: &str| {
        let stem = p.split('.').next().unwrap_or("").trim().to_uppercase();
        ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")))
    };
    let safe = |p: &str| !p.is_empty() && !taken(p) && !p.starts_with('.') && !p.ends_with(['.', ' ']) && !p.contains(['\\', ':', '*', '?', '"', '<', '>', '|']) && !p.chars().any(char::is_control);
    KINDS.contains(&ext.as_str()) && name.len() < 200 && name.split('/').all(|p| safe(p) && p != "__MACOSX")
}

/// Text from a file, however it was saved.
fn read_text(d: &[u8]) -> String {
    let wide = |big: bool| {
        let all: Vec<u16> = d[2..].chunks_exact(2).map(|p| if big { u16::from_be_bytes([p[0], p[1]]) } else { u16::from_le_bytes([p[0], p[1]]) }).collect();
        String::from_utf16_lossy(&all)
    };
    match d {
        [0xff, 0xfe, ..] => wide(false),
        [0xfe, 0xff, ..] => wide(true),
        _ => String::from_utf8_lossy(d).into_owned(),
    }
}

impl Mod {
    pub fn new(id: &str, text: &str) -> Mod {
        Mod { id: id.to_string(), home: Home::Mine, at: None, mine: false, on: true, doc: Doc::read(text), files: Arc::default(), problems: vec![], keys: vec![] }
    }

    /// Make one from its files. None if there is no `mod.txt` among them.
    fn of(id: &str, home: Home, mut files: Files) -> Option<Mod> {
        // Some people zip the folder, others only what is in it.
        let at = files.iter().filter(|f| f.0.rsplit('/').next().is_some_and(|n| n.eq_ignore_ascii_case("mod.txt"))).min_by_key(|f| f.0.len())?.0.clone();
        let inside = at[..at.len() - "mod.txt".len()].to_string();
        files.retain(|f| f.0.starts_with(&inside));
        files.iter_mut().for_each(|f| f.0 = f.0[inside.len()..].to_string());
        let n = files.iter().position(|f| f.0.eq_ignore_ascii_case("mod.txt"))?;
        let text = read_text(&files.remove(n).1);
        Some(Mod { home, files: Arc::new(files), ..Mod::new(id, &text) })
    }

    pub fn name(&self) -> String {
        let p = self.doc.quiet();
        let n: String = p.head("name").chars().take(40).collect();
        if n.trim().is_empty() { self.id.clone() } else { n }
    }

    /// The whole thing in one file, to pass on.
    pub fn zipped(&self) -> Vec<u8> {
        let mut all: Files = vec![(format!("{}/mod.txt", self.id), self.doc.text().into_bytes())];
        all.extend(self.files.iter().map(|(n, d)| (format!("{}/{n}", self.id), d.clone())));
        zip(&all)
    }

    /// Add a file, or swap it for a new one.
    pub fn put(&mut self, name: &str, data: Vec<u8>) {
        let all = Arc::make_mut(&mut self.files);
        match all.iter_mut().find(|f| f.0.eq_ignore_ascii_case(name)) {
            Some(f) => f.1 = data,
            None => all.push((name.to_string(), data)),
        }
    }

    pub fn file(&self, name: &str) -> Option<&[u8]> {
        self.files.iter().find(|f| f.0.eq_ignore_ascii_case(name)).map(|f| f.1.as_slice())
    }
}

/// Read one mod from a zip file that somebody passed on.
pub fn from_zip(id: &str, data: &[u8]) -> Option<Mod> {
    let mut files = unzip(data, wanted, BYTES)?;
    files.truncate(FILES);
    Mod::of(id, Home::Near, files)
}

/// Read one from a folder that lies somewhere else.
pub fn from_folder(id: &str, dir: &Path) -> Option<Mod> {
    Mod::of(id, Home::Near, read_folder(dir))
}

fn read_folder(dir: &Path) -> Files {
    let mut all: Files = Vec::new();
    let mut size = 0;
    let mut todo = vec![(dir.to_path_buf(), String::new(), 0)];
    while let Some((dir, before, deep)) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut here: Vec<_> = rd.flatten().collect();
        here.sort_by_key(|e| e.file_name());
        for e in here {
            let Some(name) = e.file_name().to_str().map(|n| format!("{before}{n}")) else { continue };
            let Ok(meta) = std::fs::metadata(e.path()) else { continue };
            if meta.is_dir() && deep < 2 {
                todo.push((e.path(), format!("{name}/"), deep + 1));
            } else if meta.is_file() && wanted(&name) && all.len() < FILES && size + meta.len() as usize <= BYTES {
                if let Ok(d) = std::fs::read(e.path()) {
                    size += d.len();
                    all.push((name, d));
                }
            }
        }
    }
    all
}

/// All mods in a folder, whether they are folders themselves or zip files.
fn look_in(dir: &Path, home: Home) -> Vec<Mod> {
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    let mut all: Vec<Mod> = Vec::new();
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    // Folders after zip files of the same name: they are what somebody works on.
    paths.sort_by_key(|p| (p.is_dir(), p.clone()));
    for p in paths.into_iter().take(1000) {
        let found = if p.is_dir() {
            p.file_name().and_then(|n| n.to_str()).and_then(|id| Mod::of(id, home.clone(), read_folder(&p)))
        } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) && std::fs::metadata(&p).is_ok_and(|m| m.len() < BYTES as u64) {
            p.file_stem().and_then(|n| n.to_str()).and_then(|id| from_zip(id, &std::fs::read(&p).ok()?))
        } else {
            None
        };
        let Some(mut m) = found.filter(|m| m.id.len() <= 160) else { continue };
        (m.at, m.mine) = (Some(p), home == Home::Mine);
        put_in(&mut all, m);
    }
    all
}

fn put_in(all: &mut Vec<Mod>, m: Mod) {
    match all.iter_mut().find(|x| x.id.eq_ignore_ascii_case(&m.id)) {
        Some(x) => *x = m,
        None => all.push(m),
    }
}

/// Everything there is: the game's examples, what lies next to the program and what the player has.
/// Later ones win over earlier ones of the same name.
pub fn find_all(near: Option<&Path>, mine: Option<&Path>, off: &[String]) -> Vec<Mod> {
    let mut all: Vec<Mod> = Vec::new();
    for (id, files) in EXAMPLES {
        let files = files.iter().map(|(n, d)| (n.to_string(), d.to_vec())).collect();
        all.extend(Mod::of(id, Home::Game, files));
    }
    let near = near.map_or(vec![], |d| look_in(d, Home::Near));
    let mine = mine.map_or(vec![], |d| look_in(d, Home::Mine));
    near.into_iter().chain(mine).for_each(|m| put_in(&mut all, m));
    for m in &mut all {
        m.on = !off.iter().any(|o| o.eq_ignore_ascii_case(&m.id));
    }
    // The player's own ones first.
    all.sort_by_cached_key(|m| (matches!(m.home, Home::Game), m.name().to_lowercase()));
    all
}

/// Keep a text for as long as the program runs. The same one is only kept once.
pub fn keep(s: &str) -> &'static str {
    static ALL: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    if s.is_empty() {
        return "";
    }
    let mut all = ALL.lock().unwrap_or_else(PoisonError::into_inner);
    let all = all.get_or_insert_with(HashSet::new);
    if let Some(k) = all.get(s) {
        return k;
    }
    let k: &'static str = Box::leak(s.to_string().into_boxed_str());
    all.insert(k);
    k
}

/// Everything that has a name, the game's own things and those of all mods.
#[derive(Default)]
pub struct Index {
    /// From `duck`, `rubber duck` and `mod/key` to what the game calls it.
    items: HashMap<String, &'static str>,
    liquids: HashMap<String, u16>,
    /// Where an item of a mod is described: which mod, which section.
    wrote: HashMap<String, (usize, usize)>,
}

impl Index {
    fn own() -> Index {
        let mut ix = Index::default();
        for i in catalog::base() {
            if let Act::Liquid(_) = i.act {
                continue;
            }
            ix.items.insert(i.key.to_string(), i.key);
        }
        for i in catalog::base() {
            if !matches!(i.act, Act::Liquid(_)) {
                ix.items.entry(i.name.to_lowercase()).or_insert(i.key);
            }
        }
        for (k, l) in BASE.iter().enumerate() {
            ix.liquids.insert(l.key.to_string(), k as u16);
            ix.liquids.insert(l.name.to_lowercase(), k as u16);
        }
        ix
    }
}

/// The names one mod can use: its own ones come first.
pub struct Names<'a> {
    pub all: &'a Index,
    pub id: &'a str,
}

impl Names<'_> {
    fn look<T: Copy>(&self, from: &HashMap<String, T>, word: &str, own: bool) -> Option<T> {
        let low = word.trim().to_lowercase();
        if low.is_empty() {
            return None;
        }
        let key = low.replace(' ', "_");
        let id = self.id.to_lowercase();
        let mine = from.get(&format!("{id}/{key}")).or_else(|| from.get(&format!("{id}/{low}")));
        if own {
            return mine.copied();
        }
        // What the game has itself, even if something in this mod has the same name.
        let game = [&key, &low].into_iter().find_map(|k| from.get(k.strip_prefix("game/")?));
        mine.or_else(|| from.get(&key)).or_else(|| from.get(&low)).or(game).copied()
    }
    /// An item by its short name, or by the one on the shelf.
    pub fn item(&self, word: &str) -> Option<&'static str> {
        self.look(&self.all.items, word, false)
    }
    /// The same, if it is from this very mod.
    pub fn own_item(&self, word: &str) -> Option<&'static str> {
        self.look(&self.all.items, word, true)
    }
    pub fn liquid(&self, word: &str) -> Option<u16> {
        self.look(&self.all.liquids, word, false)
    }

    /// ". Did you mean ...?", for the name of anything.
    pub fn suggest(&self, word: &str) -> String {
        let id = format!("{}/", self.id.to_lowercase());
        let all = self.all.items.keys().chain(self.all.liquids.keys()).map(|k| k.strip_prefix(&id).unwrap_or(k));
        did_you_mean(word, all.chain(["folk", "ground", "things", "anything"]).chain(MATERIALS.iter().map(|m| m.0)))
    }

    pub fn an_item(&self, w: &mut Words) -> Result<&'static str, String> {
        // Somebody may have called something "a", so articles come second.
        for _ in 0..2 {
            if let Some(k) = w.take(|s| self.item(s)) {
                return Ok(k);
            }
            if !w.eat_any(&["a", "an", "the"]) {
                break;
            }
        }
        let word = w.peek();
        if word.is_empty() {
            return Err("Which item? Its name is missing here".into());
        }
        if self.liquid(word).is_some() {
            return Err(format!("{word} is a liquid, not an item. Use splash or pour for that"));
        }
        Err(format!("There is no item called \"{word}\"{}", self.suggest(word)))
    }

    pub fn a_liquid(&self, w: &mut Words) -> Result<u16, String> {
        if let Some(k) = w.take(|s| self.liquid(s)) {
            return Ok(k);
        }
        let word = w.peek();
        if word.is_empty() {
            return Err("Which liquid? Its name is missing here".into());
        }
        let id = format!("{}/", self.id.to_lowercase());
        let all = self.all.liquids.keys().map(|k| k.strip_prefix(&id).unwrap_or(k));
        Err(format!("There is no liquid called \"{word}\"{}", did_you_mean(word, all)))
    }
}

/// More than that can't be good.
const MOST_ITEMS: usize = 20_000;
const MOST_LIQUIDS: usize = 400;

/// Something an item can be like: one of the game's, or one of a mod.
enum Like {
    Nothing,
    Base(&'static Item),
    Other(usize, usize),
}

/// Put everything that is switched on into the game. Whatever goes wrong is written down in the mod
/// it went wrong in. Worlds have to be saved before and loaded again after this.
pub fn install(mods: &mut [Mod]) {
    let (pack, places) = make(mods);
    catalog::install(pack);
    maps::install(places);
}

/// Things the game holds on to for good. Whoever only wants to have a look clears it again.
#[derive(Default)]
pub struct Attic(RefCell<Vec<Lent>>);
/// Where something lies, and what throws it away.
type Lent = (*mut (), unsafe fn(*mut ()));

impl Attic {
    pub fn lend<T: 'static>(&self, x: T) -> &'static T {
        unsafe fn free<T>(p: *mut ()) {
            drop(Box::from_raw(p.cast::<T>()));
        }
        let p = Box::into_raw(Box::new(x));
        self.0.borrow_mut().push((p.cast(), free::<T>));
        // Safety: it stays where it is until somebody promises that nobody needs it any more.
        unsafe { &*p }
    }

    /// Safety: nobody may still have anything that was lent out.
    unsafe fn clear(self) {
        for (p, free) in self.0.into_inner() {
            free(p);
        }
    }
}

/// What became of one mod: what is wrong with it, and what everything in it looks like. All lists
/// go section by section.
#[derive(Clone, Default)]
pub struct Look {
    pub problems: Vec<Problem>,
    /// The finished pictures of those that have one.
    pub pics: Vec<Option<Arc<Sprite>>>,
    /// What the letters of drawn maps stand for.
    pub tiles: Vec<Vec<(char, place::Swatch)>>,
    /// Pictures of items that are not drawn in the text, before anything was done to them, and the
    /// sheets with all parts of folk.
    pub raws: Vec<Option<Arc<Sprite>>>,
    /// What items can do.
    pub acts: Vec<Option<Act>>,
    /// What the game would call them. Empty for those that don't work yet.
    pub keys: Vec<String>,
}

/// Look at one mod, without giving any of it to the game. The others only matter if it speaks of them.
pub fn inspect(mods: &[Mod], which: usize) -> Look {
    let mut used = vec![which];
    let mut at = 0;
    while at < used.len() {
        let text = mods[used[at]].doc.text().to_lowercase();
        let more: Vec<usize> = (0..mods.len()).filter(|i| mods[*i].on && !used.contains(i) && text.contains(&format!("{}/", mods[*i].id.to_lowercase()))).collect();
        used.extend(more);
        at += 1;
    }
    used.sort_unstable();
    let me = used.iter().position(|&i| i == which).unwrap_or(0);
    let mut all: Vec<Mod> = used.iter().map(|&i| mods[i].clone()).collect();
    all[me].on = true;
    let (pack, places, ix, attic) = build(&mut all);
    let look = {
        let mut wet = BASE.to_vec();
        for l in &pack.liquids {
            match wet[..BASE.len()].iter_mut().find(|b| b.key == l.key) {
                Some(old) => *old = l.clone(),
                None => wet.push(l.clone()),
            }
        }
        let mut people: Vec<Kin> = SPECIES.iter().map(|sp| Kin { sp, sheet: None }).collect();
        people.extend(pack.folk);
        let get = |key: &str| pack.items.iter().rev().find(|i| i.key == key).or_else(|| catalog::base().iter().find(|i| i.key == key));
        let paint = |key: &str| get(key).map(|i| Arc::new(catalog::painted(i, &wet, &people)));
        let m = &all[me];
        let names = Names { all: &ix, id: &m.id };
        let page = m.doc.quiet();
        let mut look = Look { problems: m.problems.clone(), ..Look::default() };
        for (si, (s, key)) in page.sections.iter().zip(&m.keys).enumerate() {
            let made = Some(*key).filter(|k| !k.is_empty());
            look.keys.push(key.to_string());
            look.acts.push(made.and_then(get).map(|i| i.act));
            look.pics.push(match s.kind {
                Kind::Item | Kind::Folk => made.and_then(paint),
                Kind::Liquid => names.liquid(&s.key).and_then(|k| wet.get(k as usize)).map(|l| Arc::new(crate::art::props2::drop_of(l))),
                Kind::Place => None,
            });
            look.raws.push(match (s.kind, made.and_then(get).map(|i| i.act)) {
                (Kind::Item, _) if s.rows.is_empty() => {
                    let like = match like_what(s, &names, &ix, (me, si)) {
                        Ok(Like::Base(b)) => Some(Arc::new(catalog::original(b, BASE))),
                        Ok(Like::Other(a, b)) => all[a].keys.get(b).copied().filter(|k| !k.is_empty()).and_then(paint),
                        _ => None,
                    };
                    item::raw(s, &m.files, like.as_deref(), &mut Notes::default()).map(Arc::new)
                }
                (Kind::Folk, Some(Act::Folk(n))) => people.get(n).map(|k| Arc::new(crate::art::folk::sheet(&k.doll()))),
                _ => None,
            });
            look.tiles.push(if s.kind == Kind::Place { place::swatches(s, &names, &paint, &wet) } else { vec![] });
        }
        look
    };
    drop((pack.items, pack.liquids, places));
    // Safety: whatever could still point there was dropped just now, and a look only has copies.
    unsafe { attic.clear() };
    look
}

/// One place the way its text is now, with everything the installed mods bring along. All else in them
/// is cut down to its name, which makes this quick enough to do after every stroke of a brush.
pub fn preview(mods: &[Mod], which: usize, section: usize) -> Option<Map> {
    let mut all: Vec<Mod> = Vec::new();
    for (mi, m) in mods.iter().enumerate().filter(|(i, m)| m.on || *i == which) {
        let mut lines = Vec::new();
        for (si, s) in m.doc.quiet().sections.iter().enumerate() {
            if mi == which && si == section {
                lines.extend_from_slice(&m.doc.lines[s.line..s.end]);
            } else if s.kind != Kind::Place {
                lines.push(format!("[{} {}]", s.kind.word(), s.key));
                lines.extend(s.sets.iter().filter(|x| x.key == "name" || x.key == "replaces").map(|x| m.doc.lines[x.line].clone()));
            }
        }
        all.push(Mod { on: true, doc: Doc { lines }, files: if mi == which { m.files.clone() } else { Default::default() }, ..Mod::new(&m.id, "") });
    }
    let (pack, places, _, attic) = build(&mut all);
    let map = places.first().map(|p| Map { key: p.key, name: p.name, desc: p.desc, ..(p.make)(1) });
    drop((pack, places));
    // Safety: maps only have copies, and nothing else is left.
    unsafe { attic.clear() };
    map
}

/// Turn the texts of all mods into things for the game, without putting them there.
pub fn make(mods: &mut [Mod]) -> (Pack, Vec<Place>) {
    let (pack, places, ..) = build(mods);
    (pack, places)
}

fn build(mods: &mut [Mod]) -> (Pack, Vec<Place>, Index, Attic) {
    let attic = Attic::default();
    let game = Index::own();
    let mut ix = Index::own();
    let mut pages: Vec<(Page, Notes)> = Vec::new();
    for m in mods.iter() {
        let mut notes = Notes::default();
        let page = if m.on { m.doc.page(&mut notes) } else { Page::default() };
        for set in &page.head {
            const KNOWN: [&str; 5] = ["name", "author", "about", "version", "website"];
            if !KNOWN.contains(&set.key.as_str()) {
                notes.add(set.line, format!("I don't know what \"{}\" means here{}. Things go below a line like [item my_thing]", set.raw, did_you_mean(&set.key, KNOWN)));
            }
        }
        if m.on && page.sections.is_empty() && notes.0.is_empty() {
            notes.whole("There is nothing in this mod yet");
        }
        pages.push((page, notes));
    }

    // Names first, so that things can speak of each other in any order.
    let mut keys: Vec<Vec<&'static str>> = pages.iter().map(|p| vec![""; p.0.sections.len()]).collect();
    let (mut items, mut liquids, mut people) = (catalog::base().len(), BASE.len(), SPECIES.len());
    let mut numbers: HashMap<(usize, usize), u16> = HashMap::new();
    for (mi, (page, notes)) in pages.iter_mut().enumerate() {
        let id = mods[mi].id.to_lowercase();
        for (si, s) in page.sections.iter().enumerate() {
            let full = keep(&format!("{}/{}", mods[mi].id, s.key));
            let low = format!("{id}/{}", s.key);
            let title = s.get("name").map(|n| format!("{id}/{}", n.to_lowercase()));
            let too_many = items >= MOST_ITEMS || liquids >= MOST_LIQUIDS + BASE.len();
            if too_many {
                notes.add(s.line, "There are too many things in all mods together. This one is left out");
                continue;
            }
            match s.kind {
                Kind::Item | Kind::Folk => {
                    if ix.wrote.contains_key(&low) || (s.kind == Kind::Folk && ix.items.contains_key(&low)) {
                        notes.add(s.line, format!("There already is something called {} in this mod. This one is left out", s.key));
                        continue;
                    }
                    let mut key = full;
                    if let Some(set) = s.set("replaces").filter(|_| s.kind == Kind::Item) {
                        let base = Names { all: &Index::own(), id: "" }.item(&set.value);
                        match base.and_then(|k| catalog::base().iter().find(|i| i.key == k)) {
                            Some(b) if !matches!(b.act, Act::Folk(_) | Act::Plant(_)) => key = b.key,
                            _ => notes.add(set.line, format!("The game has no item called {}, so this can't take its place", set.value)),
                        }
                    }
                    ix.items.insert(low.clone(), key);
                    if let Some(t) = title {
                        ix.items.entry(t).or_insert(key);
                    }
                    if s.kind == Kind::Item {
                        ix.wrote.insert(low, (mi, si));
                    } else {
                        numbers.insert((mi, si), people as u16);
                        people += 1;
                    }
                    keys[mi][si] = key;
                    items += 1;
                }
                Kind::Liquid => {
                    let old = s.set("replaces").and_then(|set| {
                        let k = Names { all: &Index::own(), id: "" }.liquid(&set.value);
                        if k.is_none() {
                            notes.add(set.line, format!("The game has no liquid called {}, so this can't take its place", set.value));
                        }
                        k
                    });
                    let k = old.unwrap_or(liquids as u16);
                    if old.is_none() {
                        liquids += 1;
                    }
                    ix.liquids.insert(low, k);
                    if let Some(t) = title {
                        ix.liquids.entry(t).or_insert(k);
                    }
                    numbers.insert((mi, si), k);
                    keys[mi][si] = old.map_or(full, |k| BASE[k as usize].key);
                    items += 1;
                }
                Kind::Place => keys[mi][si] = full,
            }
        }
    }

    let from: Vec<&'static str> = mods.iter().map(|m| keep(&m.name())).collect();
    let mut pack = Pack::default();
    let mut places = Vec::new();

    // Liquids and folk. Their numbers are given away, so there has to be one for each of them. They
    // can be like others that come later, so go around until nothing is left to do.
    let mut todo: Vec<(usize, usize)> = numbers.keys().copied().collect();
    todo.sort_unstable();
    let folk_no: HashMap<&str, usize> = todo.iter().filter(|&&(mi, si)| pages[mi].0.sections[si].kind == Kind::Folk).map(|at| (keys[at.0][at.1], numbers[at] as usize)).collect();
    let mut wet: Vec<Option<Liquid>> = BASE.iter().cloned().map(Some).collect();
    wet.resize(liquids, None);
    let mut kin: Vec<Option<Kin>> = SPECIES.iter().map(|sp| Some(Kin { sp, sheet: None })).collect();
    kin.resize_with(people, || None);
    // Those of the game that something else takes the place of.
    let mut gone = vec![false; BASE.len()];
    for at in todo.iter().filter(|&&(mi, si)| pages[mi].0.sections[si].kind == Kind::Liquid) {
        let k = numbers[at] as usize;
        if k < BASE.len() {
            (wet[k], gone[k]) = (None, true);
        }
    }
    let mut shelf: BTreeMap<(usize, usize), Item> = BTreeMap::new();
    let mut circle = false;
    while !todo.is_empty() {
        let before = todo.len();
        for (mi, si) in std::mem::take(&mut todo) {
            let (page, notes) = &mut pages[mi];
            let s = &page.sections[si];
            let (names, base) = (Names { all: &ix, id: &mods[mi].id }, Names { all: &game, id: "" });
            let (key, n) = (keys[mi][si], numbers[&(mi, si)] as usize);
            let mut set = s.set("like");
            if let (true, Some(x)) = (std::mem::take(&mut circle), set) {
                notes.add(x.line, "These are like each other in a circle. One of them has to be itself");
                set = None;
            }
            if s.kind == Kind::Liquid {
                let mut model = BASE.get(n).cloned();
                if let Some(set) = set {
                    // Something with the same name as the one it is like means the one of the game.
                    match names.liquid(&set.value).map(|k| k as usize) {
                        Some(k) if k != n => match &wet[k] {
                            Some(l) => model = Some(l.clone()),
                            None => {
                                todo.push((mi, si));
                                continue;
                            }
                        },
                        Some(_) => match base.liquid(&set.value) {
                            Some(k) => model = Some(BASE[k as usize].clone()),
                            None => notes.add(set.line, "It can't be like itself"),
                        },
                        None => notes.add(set.line, format!("There is no liquid called {}{}", set.value, did_you_mean(&set.value, BASE.iter().map(|l| l.key)))),
                    }
                }
                let l = liquid::read(s, key, model.as_ref(), &names, notes);
                let old = catalog::base().iter().find(|i| matches!(i.act, Act::Liquid(x) if x as usize == n));
                let item = Item {
                    key: old.map_or_else(|| keep(&format!("{}/liq_{}", mods[mi].id, s.key)), |b| b.key),
                    name: l.name,
                    cat: Cat::Liquids,
                    desc: l.desc,
                    act: Act::Liquid(n as u16),
                    extra: Some(attic.lend(Extra::plain(from[mi]))),
                };
                shelf.insert((mi, si), item);
                wet[n] = Some(l);
            } else {
                let mut model = None;
                if let Some(set) = set {
                    let own = |k: &str| SPECIES.iter().position(|p| p.key == k);
                    let k = names.item(&set.value).and_then(|k| folk_no.get(k).copied().or_else(|| own(k)));
                    match k.filter(|&k| k != n).or_else(|| base.item(&set.value).and_then(own)) {
                        Some(k) => match &kin[k] {
                            Some(like) => model = Some(like),
                            None => {
                                todo.push((mi, si));
                                continue;
                            }
                        },
                        None if k == Some(n) => notes.add(set.line, "They can't be like themselves"),
                        None => notes.add(set.line, format!("There are no folk called {}{}", set.value, did_you_mean(&set.value, SPECIES.iter().map(|p| p.key)))),
                    }
                }
                let (sp, sheet) = folk::read(s, key, model, &mods[mi].files, notes);
                let sp = attic.lend(sp);
                shelf.insert((mi, si), Item { key, name: sp.name, cat: Cat::Folk, desc: sp.desc, act: Act::Folk(n), extra: Some(attic.lend(Extra::plain(from[mi]))) });
                kin[n] = Some(Kin { sp, sheet });
            }
        }
        // Nobody is left who could be first, so the next one has to begin without a model.
        circle = todo.len() == before;
    }
    pack.items.extend(shelf.into_values());
    pack.liquids.extend(wet.into_iter().enumerate().filter(|(k, _)| gone.get(*k).is_none_or(|g| *g)).filter_map(|(_, l)| l));
    pack.folk.extend(kin.into_iter().skip(SPECIES.len()).flatten());
    // Items can be like others that come later, so go around until nothing is left to do.
    let mut todo: Vec<(usize, usize)> = pages.iter().enumerate().flat_map(|(mi, p)| p.0.sections.iter().enumerate().filter(|s| s.1.kind == Kind::Item).map(move |(si, _)| (mi, si))).filter(|&(mi, si)| !keys[mi][si].is_empty()).collect();
    let mut done: HashMap<(usize, usize), Option<item::Model>> = HashMap::new();
    while !todo.is_empty() {
        let before = todo.len();
        let mut later = Vec::new();
        for (mi, si) in std::mem::take(&mut todo) {
            let (page, notes) = &mut pages[mi];
            let s = &page.sections[si];
            let names = Names { all: &ix, id: &mods[mi].id };
            let like = match like_what(s, &names, &ix, (mi, si)) {
                Ok(l) => l,
                Err((line, e)) => {
                    notes.add(line, e);
                    Like::Nothing
                }
            };
            let base;
            let model = match like {
                Like::Nothing => None,
                Like::Base(b) => {
                    base = item::Model { item: b.clone(), pic: catalog::original(b, BASE) };
                    Some(&base)
                }
                Like::Other(a, b) => match done.get(&(a, b)) {
                    Some(m) => m.as_ref(),
                    None => {
                        later.push((mi, si));
                        continue;
                    }
                },
            };
            let cx = item::Cx { names, files: &mods[mi].files, from: from[mi], attic: &attic };
            let made = item::read(s, keys[mi][si], model, &cx, notes);
            if made.is_none() {
                keys[mi][si] = "";
            }
            let model = made.map(|i| {
                pack.items.push(i.clone());
                let pic = i.extra.map_or_else(Default::default, |e| (*e.pic).clone());
                item::Model { item: i, pic }
            });
            done.insert((mi, si), model);
        }
        if later.len() == before {
            for (mi, si) in later {
                let (page, notes) = &mut pages[mi];
                let s = &page.sections[si];
                notes.add(s.set("like").map_or(s.line, |x| x.line), "These things are like each other in a circle. One of them has to be itself");
                keys[mi][si] = "";
            }
            break;
        }
        todo = later;
    }

    for (mi, (page, notes)) in pages.iter_mut().enumerate() {
        let names = Names { all: &ix, id: &mods[mi].id };
        for (si, s) in page.sections.iter().enumerate().filter(|s| s.1.kind == Kind::Place) {
            match place::read(s, keys[mi][si], &names, &mods[mi].files, notes) {
                Some(p) => places.push(p),
                None => keys[mi][si] = "",
            }
        }
    }

    for ((m, (_, mut notes)), keys) in mods.iter_mut().zip(pages).zip(keys) {
        notes.0.sort_by_key(|p| p.line);
        m.problems = notes.0;
        m.keys = keys;
    }
    (pack, places, ix, attic)
}

/// What an item says it is like.
fn like_what(s: &Section, names: &Names, ix: &Index, me: (usize, usize)) -> Result<Like, (usize, String)> {
    // Whatever takes the place of something is like it, too.
    let (set, always) = match (s.set("like"), s.set("replaces")) {
        (Some(l), _) => (l, true),
        (None, Some(r)) => (r, false),
        _ => return Ok(Like::Nothing),
    };
    if matches!(set.value.to_lowercase().as_str(), "nothing" | "none" | "no" | "") {
        return Ok(Like::Nothing);
    }
    let low = set.value.trim().to_lowercase();
    let id = names.id.to_lowercase();
    if always && key_of(&low) == s.key && !catalog::base().iter().any(|i| i.key == s.key) {
        return Err((set.line, "It can't be like itself".into()));
    }
    let wrote = |k: String| ix.wrote.get(&k).copied().filter(|&at| at != me);
    if let Some((a, b)) = wrote(format!("{id}/{}", low.replace(' ', "_"))).or_else(|| wrote(low.clone())).filter(|_| always) {
        return Ok(Like::Other(a, b));
    }
    let Some(key) = Names { all: &Index::own(), id: "" }.item(&low) else {
        return if always { Err((set.line, format!("There is no item called \"{}\"{}", set.value, names.suggest(&set.value)))) } else { Ok(Like::Nothing) };
    };
    match catalog::base().iter().find(|i| i.key == key) {
        Some(b) if matches!(b.act, Act::Folk(_)) => Err((set.line, format!("{} is one of the folk. Start this with [folk {}] instead of [item {}]", b.name, s.key, s.key))),
        Some(b) if matches!(b.act, Act::Plant(_)) => Err((set.line, "Grown plants can't be copied. Their seeds can".into())),
        Some(b) => Ok(Like::Base(b)),
        None => Ok(Like::Nothing),
    }
}

/// Take all mods out again.
pub fn uninstall() {
    catalog::install(Pack::default());
    maps::install(vec![]);
}

#[cfg(test)]
pub mod lab;
#[cfg(test)]
mod examples;
#[cfg(test)]
mod tests;
