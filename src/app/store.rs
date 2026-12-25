//! Settings, saved scenes and keepsakes on disk.

use crate::gfx::pix::Sprite;
use crate::math::clamp01;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub master: f32,
    pub effects: f32,
    pub music: f32,
    /// Music while playing: 0 calm, 1 lively, 2 none.
    pub tune: u8,
    /// Interface size: -1 smaller, 0 automatic, 1 larger.
    pub size: i32,
    pub full: bool,
    pub shake: bool,
    pub juice: bool,
    pub debris: f32,
    /// Show speed figures.
    pub figures: bool,
    /// Let the graphics card help, if there is one.
    pub card: bool,
    /// How many of the first hints have been followed.
    pub learnt: u32,
    /// Mods that are switched off.
    pub off: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { master: 0.8, effects: 0.9, music: 0.6, tune: 0, size: 0, full: false, shake: true, juice: true, debris: 30.0, figures: false, card: true, learnt: 0, off: Vec::new() }
    }
}

impl Settings {
    /// Anything missing or odd keeps its default.
    pub fn read(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let on = v == "yes";
            let num = v.parse::<f32>().ok().filter(|x| x.is_finite());
            match (k, num) {
                ("volume", Some(x)) => s.master = clamp01(x),
                ("effects", Some(x)) => s.effects = clamp01(x),
                ("music", Some(x)) => s.music = clamp01(x),
                ("tune", Some(x)) => s.tune = x.clamp(0.0, 2.0) as u8,
                ("interface size", Some(x)) => s.size = x.clamp(-1.0, 1.0) as i32,
                ("debris seconds", Some(x)) => s.debris = x.clamp(5.0, 120.0),
                ("hints followed", Some(x)) => s.learnt = x.clamp(0.0, 99.0) as u32,
                ("fullscreen", _) => s.full = on,
                ("screen shake", _) => s.shake = on,
                ("juice", _) => s.juice = on,
                ("figures", _) => s.figures = on,
                ("graphics card", _) => s.card = on,
                ("mods switched off", _) => s.off = v.split('|').map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect(),
                _ => {}
            }
        }
        s
    }

    pub fn write(&self) -> String {
        let yn = |b: bool| if b { "yes" } else { "no" };
        format!(
            "volume = {:.2}\neffects = {:.2}\nmusic = {:.2}\ntune = {}\ninterface size = {}\nfullscreen = {}\nscreen shake = {}\njuice = {}\ndebris seconds = {:.0}\nfigures = {}\ngraphics card = {}\nhints followed = {}\nmods switched off = {}\n",
            self.master,
            self.effects,
            self.music,
            self.tune,
            self.size,
            yn(self.full),
            yn(self.shake),
            yn(self.juice),
            self.debris,
            yn(self.figures),
            yn(self.card),
            self.learnt,
            self.off.join(" | ")
        )
    }
}

/// A folder to keep things in. Everything still works without one, it just isn't remembered.
pub struct Store {
    dir: Option<PathBuf>,
    /// The write going on in the background, if any.
    busy: Mutex<Option<JoinHandle<()>>>,
}

pub struct Entry {
    pub name: String,
    pub when: SystemTime,
}

impl Store {
    pub fn none() -> Store {
        Store { dir: None, busy: Mutex::default() }
    }
    pub fn at(dir: PathBuf) -> Store {
        Store { dir: Some(dir), busy: Mutex::default() }
    }

    pub fn folder(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// Where the player's own mods are.
    pub fn mods(&self) -> Option<PathBuf> {
        self.wait();
        self.dir.as_ref().map(|d| d.join("mods"))
    }

    /// Put a file or a folder aside, where it can still be found. Returns its new name.
    pub fn bury(&self, sub: &str, name: &str) -> Option<String> {
        self.wait();
        let dir = self.dir.as_ref().filter(|d| d.join(sub).join(name).exists())?;
        let grave = dir.join("thrown away");
        std::fs::create_dir_all(&grave).ok()?;
        let plain = name.rsplit('/').next()?;
        let new = std::iter::once(plain.to_string()).chain((2..1000).map(|i| format!("{i} {plain}"))).find(|n| !grave.join(n).exists())?;
        std::fs::rename(dir.join(sub).join(name), grave.join(&new)).ok()?;
        Some(new)
    }

    /// Let a background write finish, so nobody gets in its way.
    fn wait(&self) {
        if let Some(h) = self.busy.lock().ok().and_then(|mut b| b.take()) {
            let _ = h.join();
        }
    }

    /// `SQUASHBOX_DATA`, else a `squashbox-data` folder next to the program, else wherever the
    /// system keeps such things.
    pub fn open() -> Store {
        if let Some(d) = std::env::var_os("SQUASHBOX_DATA").filter(|d| !d.is_empty()) {
            return Store::at(d.into());
        }
        let here = std::env::current_exe().ok().and_then(|e| home(&e).map(|p| p.join("squashbox-data")));
        if let Some(d) = here.filter(|d| d.is_dir()) {
            return Store::at(d);
        }
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let base = if cfg!(windows) {
            var("APPDATA").map(|p| p.join("Squashbox"))
        } else if cfg!(target_os = "macos") {
            var("HOME").map(|p| p.join("Library/Application Support/Squashbox"))
        } else {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|p| p.join(".local/share"))).map(|p| p.join("squashbox"))
        };
        Store { dir: base, busy: Mutex::default() }
    }

    pub fn read(&self, file: &str) -> Option<Vec<u8>> {
        self.wait();
        std::fs::read(self.dir.as_ref()?.join(file)).ok()
    }

    pub fn write(&self, file: &str, data: &[u8]) -> bool {
        self.wait();
        self.dir.as_ref().is_some_and(|d| put(&d.join(file), data).is_ok())
    }

    /// The same without holding anybody up. Nothing is said if it goes wrong.
    pub fn write_later(&self, file: &str, data: Vec<u8>) {
        self.wait();
        let Some(path) = self.dir.as_ref().map(|d| d.join(file)) else { return };
        let h = std::thread::Builder::new().spawn(move || drop(put(&path, &data)));
        if let (Ok(h), Ok(mut b)) = (h, self.busy.lock()) {
            *b = Some(h);
        }
    }

    pub fn remove(&self, file: &str) -> bool {
        self.dir.as_ref().is_some_and(|d| std::fs::remove_file(d.join(file)).is_ok())
    }

    /// Files with an extension inside a subfolder, newest first.
    pub fn list(&self, sub: &str, ext: &str) -> Vec<Entry> {
        let Some(dir) = &self.dir else { return Vec::new() };
        let Ok(rd) = std::fs::read_dir(dir.join(sub)) else { return Vec::new() };
        let mut v: Vec<Entry> = rd
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if p.extension()?.to_str()? != ext {
                    return None;
                }
                let when = e.metadata().ok()?.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                Some(Entry { name: p.file_stem()?.to_str()?.to_string(), when })
            })
            .collect();
        v.sort_by(|a, b| b.when.cmp(&a.when).then(a.name.cmp(&b.name)));
        v
    }
}

/// Where mods can lie next to the program.
pub fn beside() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|e| home(&e).map(|p| p.join("mods")))
}

/// The folder a program lies in. For a Mac app that is the one with `Squashbox.app` in it, and not
/// the one with the program, which is well hidden inside.
fn home(exe: &Path) -> Option<&Path> {
    let dir = exe.parent()?;
    let app = dir.ancestors().nth(2).filter(|a| dir.ends_with("Contents/MacOS") && a.extension().is_some_and(|e| e == "app"));
    app.map_or(Some(dir), Path::parent)
}

/// Written to the side first, so a crash never leaves half a file.
fn put(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let side = path.with_extension("part");
    std::fs::write(&side, data)?;
    std::fs::rename(&side, path)
}

/// Turn whatever the player typed into a safe file name.
pub fn file_name(s: &str) -> String {
    let mut t: String = s.trim().chars().map(|c| if c.is_alphanumeric() || " -_'".contains(c) { c } else { '-' }).take(40).collect();
    t = t.trim().to_string();
    if t.is_empty() {
        t = "Unnamed".into();
    }
    // Windows keeps a few names for itself.
    let up = t.to_uppercase();
    let taken = ["CON", "PRN", "AUX", "NUL"].contains(&up.as_str()) || (up.len() == 4 && (up.starts_with("COM") || up.starts_with("LPT")));
    if taken {
        t.push('-');
    }
    t
}

const MARK: &[u8; 4] = b"PICT";

/// Put a small picture on the end of a scene file.
pub fn with_picture(mut data: Vec<u8>, pic: &Sprite) -> Vec<u8> {
    let at = data.len() as u32;
    data.extend((pic.w as u16).to_le_bytes());
    data.extend((pic.h as u16).to_le_bytes());
    for &c in &pic.col {
        data.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
    }
    data.extend(at.to_le_bytes());
    data.extend(MARK);
    data
}

/// The picture on the end of a scene file, if it has one.
pub fn picture_in(data: &[u8]) -> Option<Sprite> {
    let n = data.len();
    if n < 12 || &data[n - 4..] != MARK {
        return None;
    }
    let at = u32::from_le_bytes(data[n - 8..n - 4].try_into().ok()?) as usize;
    let d = data.get(at..n - 8)?;
    let size = |i: usize| Some(u16::from_le_bytes(d.get(i..i + 2)?.try_into().ok()?) as i32);
    let (w, h) = (size(0)?, size(2)?);
    if w == 0 || h == 0 || w > 1024 || h > 1024 || d.len() != 4 + (w * h * 3) as usize {
        return None;
    }
    let mut s = Sprite::new(w, h);
    for (c, p) in s.col.iter_mut().zip(d[4..].chunks_exact(3)) {
        *c = ((p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32).max(1);
    }
    Some(s)
}

/// "just now", "3 hours ago" and so on.
pub fn ago(t: SystemTime) -> String {
    let s = SystemTime::now().duration_since(t).map_or(0, |d| d.as_secs());
    let some = |n: u64, what: &str| format!("{n} {what}{} ago", if n == 1 { "" } else { "s" });
    match s {
        0..=59 => "just now".into(),
        60..=3599 => some(s / 60, "minute"),
        3600..=86_399 => some(s / 3600, "hour"),
        _ => some(s / 86_400, "day"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip() {
        let off = vec!["Mad Lab".to_string(), "x=y".to_string()];
        let s = Settings { master: 0.35, tune: 2, size: -1, full: true, shake: false, card: false, debris: 55.0, learnt: 4, off, ..Settings::default() };
        assert_eq!(Settings::read(&s.write()), s);
        assert_eq!(Settings::read("garbage\nvolume = NaN\nmusic=9\n= =\n"), Settings { music: 1.0, ..Settings::default() });
    }

    #[test]
    fn names_are_safe() {
        assert_eq!(file_name("  ../../etc: passwd? "), "------etc- passwd-");
        assert_eq!(file_name(""), "Unnamed");
        assert_eq!(file_name("con"), "con-");
        assert_eq!(file_name("Zażółć gęślą"), "Zażółć gęślą");
    }

    #[test]
    fn home_is_outside_a_mac_app() {
        let at = |s: &str| home(Path::new(s)).map(|p| p.to_str().unwrap().to_string()).unwrap();
        assert_eq!(at("/games/squashbox"), "/games");
        assert_eq!(at("/games/Squashbox.app/Contents/MacOS/squashbox"), "/games");
        assert_eq!(at("/games/Contents/MacOS/squashbox"), "/games/Contents/MacOS");
    }

    #[test]
    fn pictures_ride_along() {
        let mut p = Sprite::new(5, 3);
        for (i, c) in p.col.iter_mut().enumerate() {
            *c = 0x102030 + i as u32;
        }
        let f = with_picture(vec![1, 2, 3], &p);
        assert_eq!(picture_in(&f).unwrap().col, p.col);
        assert!(picture_in(&f[..f.len() - 1]).is_none());
        assert!(picture_in(b"PICT").is_none());
        assert!(picture_in(b"\xff\xff\xff\xff\xff\xff\xff\xffPICT").is_none());
    }

    #[test]
    fn files_come_and_go() {
        let dir = std::env::temp_dir().join(format!("squashbox-test-{}", std::process::id()));
        let s = Store::at(dir.clone());
        assert!(s.list("scenes", "sqsh").is_empty());
        s.write_later("scenes/One.sqsh", vec![1; 3_000_000]);
        s.write_later("scenes/One.sqsh", vec![2; 1_000_000]);
        assert!(s.write("scenes/One.sqsh", b"hello"));
        assert_eq!(s.read("scenes/One.sqsh").as_deref(), Some(&b"hello"[..]));
        assert_eq!(s.list("scenes", "sqsh").len(), 1);
        assert!(s.remove("scenes/One.sqsh"));
        assert!(s.list("scenes", "sqsh").is_empty());
        // What gets thrown away can still be found.
        for want in ["Mine", "2 Mine"] {
            assert!(s.write("mods/Mine/mod.txt", b"name = Mine"));
            assert_eq!(s.bury("mods", "Mine").as_deref(), Some(want));
            assert!(dir.join("thrown away").join(want).join("mod.txt").is_file() && !dir.join("mods/Mine").exists());
        }
        assert_eq!(s.bury("mods", "Mine"), None);
        assert!(!Store::none().write("x", b"y"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
