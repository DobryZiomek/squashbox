//! What the program does about mods: find them, write them down, and swap them while a world is running.

use super::workshop::guide;
use super::*;
use crate::game::catalog::items;

/// The mod that new places go into.
const PLACES: &str = "My Places";

impl App {
    fn mod_no(&self, id: &str) -> Option<usize> {
        self.mods.iter().position(|m| m.id.eq_ignore_ascii_case(id))
    }

    /// Everything the player can do to mods as a whole.
    pub(super) fn chore(&mut self, c: Chore) {
        match c {
            Chore::Flip(id) => {
                let Some(i) = self.mod_no(&id) else { return };
                self.mods[i].on = !self.mods[i].on;
                self.reload();
            }
            Chore::New(name) => {
                let id = self.free_id(&name);
                let mut m = Mod::new(&id, &workshop::starter(&name));
                (m.at, m.mine) = (self.store.mods().map(|d| d.join(&id)), true);
                self.mods.insert(0, m);
                if !self.write_mod(0, None) {
                    self.say("There is no folder to keep it in. It lasts until you quit".into(), true);
                }
                self.reload();
                self.chore(Chore::Edit(id));
            }
            Chore::Edit(id) => {
                self.write_down();
                let Some(i) = self.mod_no(&id) else { return };
                self.work_on(i);
                self.open(Page::Workshop);
            }
            Chore::Found { name, kind, size, seed } => self.found(&name, &workshop::plot(kind, size, seed, &name)),
            Chore::Build(key) => self.build(&key),
            Chore::Share(id) => {
                self.write_down();
                let Some(i) = self.mod_no(&id) else { return };
                let name = format!("{}.zip", self.mods[i].id);
                if self.store.write(&format!("shared/{name}"), &self.mods[i].zipped()) {
                    self.open = self.store.folder().map(|d| d.join("shared"));
                    self.answer(Ask::Say(format!("Packed into {name}. Pass it on!")));
                    self.ui.sounds.push(Sfx::Save);
                } else {
                    self.answer(Ask::Nope("Could not write the file".into()));
                }
            }
            Chore::Reload => {
                self.write_down();
                self.fetch();
                self.reload();
                let bad = self.mods.iter().filter(|m| m.on && !m.problems.is_empty()).count();
                match bad {
                    0 => self.answer(Ask::Say("Everything read again".into())),
                    1 => self.answer(Ask::Nope("Read again. One of them has problems".into())),
                    n => self.answer(Ask::Nope(format!("Read again. {n} of them have problems"))),
                }
            }
            Chore::Folder => match self.store.mods().filter(|d| std::fs::create_dir_all(d).is_ok()) {
                Some(d) => {
                    let there = std::fs::read_to_string(d.join(guide::FILE)).ok();
                    if there.is_none_or(|t| guide::older(&t)) {
                        self.store.write(&format!("mods/{}", guide::FILE), guide::kept().as_bytes());
                    }
                    self.open = Some(d);
                }
                None => self.answer(Ask::Nope("There is no folder to keep things in".into())),
            },
            Chore::Store => self.write_down(),
            Chore::Take(key) => {
                if let Some(n) = maps::find(&key) {
                    self.answer(Ask::Go(Go::Map(n)));
                } else if catalog::find(&key).is_some() {
                    self.take(key);
                }
            }
            Chore::Try(kind, key) => self.try_out(kind, &key),
            Chore::Furnish => self.furnish(),
        }
    }

    /// Put this mod on the bench. What isn't the player's own gets copied first.
    fn work_on(&mut self, i: usize) {
        if self.mods[i].home != Home::Mine {
            // The one in the player's folder wins over the other one of the same name.
            let m = &mut self.mods[i];
            (m.home, m.at, m.mine) = (Home::Mine, self.store.mods().map(|d| d.join(&m.id)), true);
            self.write_mod(i, None);
            self.say("This is a copy of your own. Throw it away to get the old one back".into(), false);
        }
        let id = self.mods[i].id.clone();
        self.rack.which = id.clone();
        if self.shop.as_ref().is_none_or(|s| s.id != id) {
            self.shop = Some(Box::new(Workshop::new(&id)));
        }
    }

    // ---- building places ----------------------------------------------------------------

    /// A new place, in the mod with everything the player has built so far.
    fn found(&mut self, name: &str, lines: &[String]) {
        self.write_down();
        let mine = |m: &Mod| m.home == Home::Mine && m.id == PLACES;
        let i = self.mods.iter().position(mine).unwrap_or_else(|| {
            let id = self.free_id(PLACES);
            let mut m = Mod::new(&id, "name = My Places\nabout = Places I have built.\nversion = 1\n");
            (m.at, m.mine) = (self.store.mods().map(|d| d.join(&id)), true);
            self.mods.insert(0, m);
            0
        });
        self.work_on(i);
        let m = &mut self.mods[i];
        m.on = true;
        let Some(key) = self.shop.as_mut().map(|s| s.found(m, name, lines)) else { return };
        let key = format!("{}/{key}", m.id);
        if !self.write_mod(i, None) {
            self.say("There is no folder to keep it in. It lasts until you quit".into(), true);
        }
        self.reload();
        self.build(&key);
    }

    /// Off to the place with this key, with a trowel in hand.
    fn build(&mut self, key: &str) {
        self.write_down();
        let spot = |m: &Mod| m.keys.iter().position(|k| *k == key);
        let Some((i, n)) = self.mods.iter().enumerate().find_map(|(i, m)| Some((i, spot(m)?))) else { return };
        self.work_on(i);
        if let Some(shop) = &mut self.shop {
            shop.site(&self.mods[i], n);
        }
        let Some(there) = maps::find(key) else { return };
        if !self.title && self.play.map == there && self.wipe.is_none() {
            self.play.relax();
            self.play.menu = None;
            self.ui.focus = 0;
            self.pages = vec![Page::Builder];
            self.ui.sounds.push(Sfx::Open);
        } else {
            self.answer(Ask::Go(Go::Build(there)));
        }
    }

    /// Put the trowel down and see how the place works.
    pub(super) fn try_place(&mut self) {
        self.write_down();
        let key = maps::places().get(self.play.map).map_or("", |p| p.key);
        let hand = self.held();
        self.play.relax();
        self.swap();
        let Some(there) = maps::find(key) else {
            self.play = play::party();
            (self.title, self.age) = (true, 0.0);
            return self.say("That place is gone".into(), true);
        };
        // The world to build in only looked like it. This one is furnished, and moves.
        self.play = {
            let mut p = Play::visit(there, 1);
            p.succeed(&self.play);
            p
        };
        self.hold(hand);
        self.unsaved = 0.0;
        self.rules = false;
    }

    /// Take a place out of its mod. Its text can still be found later.
    pub(super) fn scrap_place(&mut self, key: &str) {
        self.write_down();
        let spot = |m: &Mod| m.keys.iter().position(|k| *k == key);
        let Some((i, n)) = self.mods.iter().enumerate().filter(|m| m.1.home == Home::Mine).find_map(|(i, m)| Some((i, spot(m)?))) else { return };
        self.work_on(i);
        let m = &mut self.mods[i];
        let Some((name, text)) = self.shop.as_mut().and_then(|s| s.scrap(m, n)) else { return };
        let name = store::file_name(&name);
        let file = |n: &str| format!("thrown away/{n}.txt");
        let name = std::iter::once(name.clone()).chain((2..1000).map(|i| format!("{name} {i}"))).find(|n| self.store.read(&file(n)).is_none()).unwrap_or(name);
        self.store.write(&file(&name), text.as_bytes());
        self.write_down();
        self.reload();
        self.say(format!("Its text lies in the folder \"thrown away\" now, as {name}.txt"), false);
    }

    /// Take something into the hand, in a place where one can try it.
    fn take(&mut self, key: String) {
        if self.title {
            self.hand = Some(key);
            self.answer(Ask::Go(Go::Map(1)));
        } else {
            self.pages.clear();
            self.ui.focus = 0;
            self.play.choose(catalog::find(&key).map(Pick::Item));
            self.ui.sounds.push(Sfx::Spawn);
        }
    }

    fn try_out(&mut self, kind: Kind, key: &str) {
        self.write_down();
        let Some(i) = self.shop.as_ref().and_then(|s| self.mod_no(&s.id)) else { return };
        self.mods[i].on = true;
        self.reload();
        let m = &self.mods[i];
        let n = m.doc.quiet().sections.iter().position(|s| s.kind == kind && s.key == key);
        let real = n.and_then(|n| m.keys.get(n)).copied().unwrap_or("");
        let real = match kind {
            Kind::Liquid => {
                let wet = crate::game::liquid::find_liquid(real);
                wet.and_then(|k| items().iter().find(|i| matches!(i.act, Act::Liquid(x) if x == k))).map_or("", |i| i.key)
            }
            _ => real,
        };
        if real.is_empty() {
            self.answer(Ask::Nope("This can't work yet. Have a look at its problems first".into()));
        } else {
            self.chore(Chore::Take(real.to_string()));
        }
    }

    /// Everything that stands around becomes part of the place, instead of what the place put there.
    fn furnish(&mut self) {
        let key = maps::places().get(self.play.map).map_or("", |p| p.key);
        let spot = |m: &Mod| m.keys.iter().position(|k| *k == key);
        let Some((i, n)) = self.mods.iter().enumerate().filter(|m| m.1.home == Home::Mine).find_map(|(i, m)| Some((i, spot(m)?))) else { return };
        self.write_down();
        self.play.relax();
        let all = self.play.g.pack_all();
        let id = self.mods[i].id.clone();
        if self.shop.as_ref().is_none_or(|s| s.id != id) {
            self.shop = Some(Box::new(Workshop::new(&id)));
        }
        if let Some(shop) = &mut self.shop {
            shop.furnish(&mut self.mods[i], n, all);
        }
        self.write_down();
        self.reload();
        self.pages.clear();
        self.answer(Ask::Say("All this belongs to the place from now on".into()));
        self.ui.sounds.push(Sfx::Save);
    }

    pub(super) fn scrap_mod(&mut self, name: &str) {
        let Some(i) = self.mod_no(name) else { return };
        let m = self.mods.remove(i);
        if self.shop.as_ref().is_some_and(|s| s.id == m.id) {
            self.shop = None;
            self.pages.retain(|p| !matches!(p, Page::Workshop | Page::Builder));
        }
        let file = m.at.as_ref().and_then(|p| p.file_name()?.to_str());
        let grave = file.and_then(|n| self.store.bury("mods", n));
        self.fetch();
        self.reload();
        if let Some(n) = grave {
            self.say(format!("It lies in the folder \"thrown away\" now, as {n}"), false);
        }
    }

    /// There is nothing around that could show this folder, so at least say where it is.
    pub fn point_to(&mut self, dir: &Path) {
        let home = std::env::var_os("HOME").filter(|h| !h.is_empty());
        let name = match home.and_then(|h| dir.strip_prefix(h).ok()) {
            Some(rest) => format!("~/{}", rest.display()),
            None => dir.display().to_string(),
        };
        self.answer(Ask::Say(format!("It is here: {name}")));
    }

    /// Somebody dropped a file on the window.
    pub fn dropped(&mut self, path: &Path) {
        let Some(name) = path.file_stem().and_then(|n| n.to_str()).map(store::file_name) else { return };
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let folder = path.is_dir();
        let small = std::fs::metadata(path).is_ok_and(|m| m.len() < mods::BYTES as u64);
        if !folder && (!["zip", "png"].contains(&ext.as_str()) || !small) {
            return self.answer(Ask::Nope("Drop a mod here, as a folder or a zip file. Or a PNG picture into the Workshop".into()));
        }
        if ext == "png" && !folder {
            let Ok(data) = std::fs::read(path) else { return self.answer(Ask::Nope("That file can't be read".into())) };
            let here = self.pages.last() == Some(&Page::Workshop);
            let i = self.shop.as_ref().filter(|_| here).and_then(|s| self.mod_no(&s.id));
            let (Some(i), Some(shop)) = (i, &mut self.shop) else {
                return self.answer(Ask::Nope("Open the Workshop first, and choose what this is a picture of".into()));
            };
            let said = shop.picture(&mut self.mods[i], &format!("{name}.png"), data);
            return self.answer(said.map_or_else(Ask::Nope, Ask::Say));
        }
        let found = if folder { mods::from_folder(&name, path) } else { std::fs::read(path).ok().and_then(|d| mods::from_zip(&name, &d)) };
        let Some(mut m) = found else {
            return self.answer(Ask::Nope("There is no mod.txt in there, so it can't be a mod".into()));
        };
        self.write_down();
        if self.mod_no(&name).is_some_and(|i| self.mods[i].home == Home::Mine) {
            m.id = self.free_id(&name);
        }
        let id = m.id.clone();
        let file = format!("{id}.zip");
        // An older one with the same name can still be found if somebody misses it.
        self.store.bury("mods", &file);
        if self.store.write(&format!("mods/{file}"), &m.zipped()) {
            self.fetch();
        } else {
            self.mods.retain(|o| !o.id.eq_ignore_ascii_case(&id));
            m.mine = true;
            self.mods.insert(0, m);
        }
        self.reload();
        self.rack.which = id;
        if self.wipe.is_none() && !matches!(self.pages.last(), Some(Page::Mods)) {
            self.open(Page::Mods);
        }
        self.answer(Ask::Say(format!("{} is in the game now", self.mod_no(&self.rack.which).map_or(name, |i| self.mods[i].name()))));
        self.ui.sounds.push(Sfx::Save);
    }

    // ---- files --------------------------------------------------------------------------

    /// A name for a new folder that nobody has yet.
    fn free_id(&self, name: &str) -> String {
        let name = store::file_name(name);
        let dir = self.store.mods();
        let taken = |n: &str| self.mod_no(n).is_some() || dir.as_ref().is_some_and(|d| d.join(n).exists());
        if !taken(&name) {
            return name;
        }
        (2..).map(|i| format!("{name} {i}")).find(|n| !taken(n)).unwrap_or(name)
    }

    /// Write one of the player's mods down: the text, and these files or all of them.
    fn write_mod(&self, i: usize, files: Option<&[String]>) -> bool {
        let m = &self.mods[i];
        let text = self.store.write(&format!("mods/{}/mod.txt", m.id), m.doc.text().as_bytes());
        let mut all = m.files.iter().filter(|f| files.is_none_or(|n| n.contains(&f.0)));
        text && all.all(|(n, d)| self.store.write(&format!("mods/{}/{n}", m.id), d))
    }

    /// Write down whatever was changed in the Workshop since the last time.
    pub(super) fn write_down(&mut self) {
        let Some(i) = self.shop.as_ref().and_then(|s| self.mod_no(&s.id)) else { return };
        let Some(work) = self.shop.as_ref().and_then(|s| s.unsaved(&self.mods[i])) else { return };
        for name in &work.gone {
            self.store.bury(&format!("mods/{}", self.mods[i].id), name);
        }
        if self.write_mod(i, Some(&work.new)) {
            if let Some(s) = &mut self.shop {
                s.kept(&self.mods[i]);
            }
        }
    }

    /// See what is in the folders now.
    fn fetch(&mut self) {
        let new = mods::find_all(self.near.as_deref(), self.store.mods().as_deref(), &self.set.off);
        let old = std::mem::replace(&mut self.mods, new);
        // Without a folder they only live in here, and so does what could not be written.
        let lost = |m: &Mod| self.shop.as_ref().is_some_and(|s| s.id == m.id && s.unsaved(m).is_some());
        let keep: Vec<Mod> = old.into_iter().filter(|m| m.home != Home::Game && (self.store.folder().is_none() || lost(m))).collect();
        for m in keep.into_iter().rev() {
            self.mods.retain(|o| !o.id.eq_ignore_ascii_case(&m.id));
            self.mods.insert(0, m);
        }
        // Somebody may have changed the text with another program.
        let i = self.shop.as_ref().and_then(|s| self.mod_no(&s.id)).filter(|&i| self.mods[i].home == Home::Mine);
        match (i, &mut self.shop) {
            (Some(i), Some(s)) => s.refresh(&self.mods[i]),
            _ => {
                self.shop = None;
                self.pages.retain(|p| !matches!(p, Page::Workshop | Page::Builder));
            }
        }
    }

    // ---- swapping -----------------------------------------------------------------------

    /// Put the mods into the game the way they are now. A world that is running goes on with them.
    pub(super) fn reload(&mut self) {
        // Those that aren't around right now stay switched off.
        let gone: Vec<String> = self.set.off.iter().filter(|o| self.mod_no(o).is_none()).cloned().collect();
        self.set.off = gone.into_iter().chain(self.mods.iter().filter(|m| !m.on).map(|m| m.id.clone())).collect();

        self.play.relax();
        self.play.menu = None;
        let hand = self.held();
        let world = (!self.title).then(|| self.play.g.save(self.play.map, self.play.at, self.play.half().y * 2.0));
        self.remember();
        self.swap();
        self.resume = self.store.read(LAST).is_some_and(|d| Game::peek(&d).is_some());

        let Some(world) = world else {
            self.play = play::party();
            return;
        };
        let Some((g, map, ..)) = Game::load(&world) else {
            self.play = play::party();
            self.title = true;
            self.age = 0.0;
            self.say("That place was part of the mod. Continue leads back once it is on again".into(), true);
            return;
        };
        let lost = g.lost;
        let mut new = Play::with(g, map);
        new.succeed(&self.play);
        self.play = new;
        self.hold(hand);
        self.missing(lost);
    }

    /// The mods as they are now, instead of those that were in the game. Worlds need to be put away
    /// before, and taken out again after this.
    fn swap(&mut self) {
        install(&mut self.mods);
        self.rack.forget();
        self.maps = postcards();
        self.stall.keeps = keepsakes(&self.store, &self.mods, &self.stall.keeps);
    }

    /// What the player has chosen, and had chosen before, by name. Numbers change with the mods.
    fn held(&self) -> [Option<(bool, String)>; 2] {
        [&self.play.pick, &self.play.last].map(|k| {
            k.as_ref().map(|k| match k {
                Pick::Item(i) => (true, items()[*i as usize].key.to_string()),
                Pick::Clip(c) => (false, c.name.clone()),
            })
        })
    }

    fn hold(&mut self, hand: [Option<(bool, String)>; 2]) {
        let [pick, last] = hand.map(|k| match k? {
            (true, key) => catalog::find(&key).map(Pick::Item),
            (false, name) => self.stall.keeps.iter().find(|c| c.name == name).map(|c| Pick::Clip(c.clone())),
        });
        (self.play.pick, self.play.last) = (pick, last);
    }
}
