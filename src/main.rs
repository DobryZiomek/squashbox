//! The desktop shell: a window, something to paint on, an audio stream and a clock.
//! Everything else lives in the dependency-free library next door.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod gpu;
mod sound;

use squashbox_core::app::store::{self, Store};
use squashbox_core::app::workshop::guide;
use squashbox_core::app::{logo, pointer_art, App, Button, Key, Pointer};
use squashbox_core::audio::{self, SharedDesk};
use squashbox_core::gfx::pix::Sprite;
use squashbox_core::gfx::view::Paper;
use squashbox_core::phys::fluid::mill;
use squashbox_core::{art, bench, film};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CustomCursor, Fullscreen, Icon, Window, WindowId};

const HELP: &str = "\
SQUASHBOX, a sandbox full of living gourds and bad ideas.

  squashbox                    play
  squashbox --bench            measure how fast it runs here
  squashbox --check [SECONDS]  open the real window for a moment and time the frames,
                               first with the graphics card and then without
  squashbox --shot DIR [NAME]  render the scripted scenes, or just one
  squashbox --pictures DIR     render the pictures in the README
  squashbox --sheet DIR        render every sprite
  squashbox --wav DIR          write every sound and tune as a WAV file
  squashbox --icon FILE        write the icon: .ico for Windows, .icns for macOS, or .png
  squashbox --guide FILE       write the guide to making mods into a .txt, or bring the lists in
                               MODDING.md up to date

Saved worlds, pictures and settings live in the folder SQUASHBOX_DATA names, else in
squashbox-data next to the program if there is one, else where the system keeps such things.";

/// Something went wrong, and whoever started the program should hear of it.
static FAILED: AtomicBool = AtomicBool::new(false);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        speak();
    }
    let dir = args.get(1).map_or(".", |s| s.as_str());
    match args.first().map(|s| s.as_str()) {
        Some("--sheet") => art::sheet::dump(dir).unwrap(),
        Some("--shot") => film::run(dir, args.get(2).map(|s| s.as_str())),
        Some("--pictures") => film::pictures(dir),
        Some("--icon") => std::fs::write(dir, logo::icon_file(dir)).unwrap(),
        Some("--guide") if dir.ends_with(".txt") => std::fs::write(dir, guide::plain()).unwrap(),
        Some("--guide") => match std::fs::read_to_string(dir).map_err(|e| e.to_string()).and_then(|t| guide::fresh(&t)) {
            Ok(t) => std::fs::write(dir, t).unwrap(),
            Err(e) => sorry(e, true),
        },
        Some("--bench") => {
            bench::game();
            bench::physics();
        }
        Some("--check") => run(Some(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(4.0))),
        Some("--wav") => {
            let bank = audio::Bank::render();
            for &s in audio::Sfx::ALL {
                audio::save_wav(&format!("{dir}/{}.wav", s.name()), 1, bank.clip(bank.pick(s, 0))).unwrap();
            }
            for tune in audio::Tune::ALL {
                audio::save_wav(&format!("{dir}/tune {}.wav", tune.title()), 2, &audio::music::render(tune)).unwrap();
            }
        }
        None => run(None),
        Some(_) => println!("{HELP}"),
    }
    if FAILED.load(Ordering::Relaxed) { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// Answer in the terminal this was started from. Windows gives programs with windows none.
fn speak() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32", kind = "raw-dylib")]
        extern "system" {
            fn AttachConsole(process: u32) -> i32;
        }
        // Safety: takes a number, and it is fine if there is no terminal to attach to.
        unsafe { AttachConsole(u32::MAX) };
    }
}

/// If the worst happens, leave a note and say so instead of vanishing without a word.
fn last_words(folder: Option<PathBuf>, desk: SharedDesk) {
    std::panic::set_hook(Box::new(move |why| {
        let mut say = format!("SQUASHBOX {} tripped over itself and has to stop.\n", env!("CARGO_PKG_VERSION"));
        let note = format!("{say}\n{why}\n");
        eprintln!("{note}");
        // Whoever tripped may still be holding the desk, so only if it is free.
        if let Ok(mut d) = desk.try_lock() {
            d.hush();
        }
        if let Some(d) = &folder {
            // The first time anybody plays, the folder isn't there yet.
            let f = d.join("crash.txt");
            if std::fs::create_dir_all(d).and_then(|()| std::fs::write(&f, &note)).is_ok() {
                say += &format!("\nWhat went wrong is written down in\n{}\n", f.display());
            }
        }
        say += "\nWorlds are saved every minute. Choose Continue when you come back.";
        alert(&say);
    }));
}

/// Say why there is no game, in the terminal and in a box for those who have none.
fn sorry(text: String, quiet: bool) {
    FAILED.store(true, Ordering::Relaxed);
    eprintln!("{text}");
    if !quiet {
        alert(&text);
    }
}

/// A plain message box.
fn alert(text: &str) {
    #[cfg(windows)]
    {
        #[link(name = "user32", kind = "raw-dylib")]
        extern "system" {
            fn MessageBoxW(owner: *const u8, text: *const u16, title: *const u16, kind: u32) -> i32;
        }
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (text, title) = (wide(text), wide("SQUASHBOX"));
        // Error sign, on top of the frozen game window. Safety: both texts end in a zero and
        // outlive the call.
        unsafe { MessageBoxW(std::ptr::null(), text.as_ptr(), title.as_ptr(), 0x10 | 0x2000 | 0x1_0000) };
    }
    #[cfg(target_os = "macos")]
    let boxes = [vec!["osascript", "-e", "on run argv", "-e", "display alert \"SQUASHBOX\" message (item 1 of argv)", "-e", "end run", text]];
    // Linux and FreeBSD have no box of their own, but every desktop brings a program that shows one.
    #[cfg(all(unix, not(target_os = "macos")))]
    let boxes = [
        vec!["zenity", "--error", "--no-markup", "--title", "SQUASHBOX", "--text", text],
        vec!["kdialog", "--title", "SQUASHBOX", "--error", text],
        vec!["xmessage", "-center", text],
    ];
    #[cfg(unix)]
    for b in boxes {
        if std::process::Command::new(b[0]).args(&b[1..]).status().is_ok() {
            return;
        }
    }
}

/// Open the window and play. With `check`, visit a map for that many seconds and report instead.
fn run(check: Option<f32>) {
    let store = if check.is_some() { Store::none() } else { Store::open() };
    let desk = SharedDesk::default();
    if check.is_none() {
        last_words(store.folder().map(|p| p.to_path_buf()), desk.clone());
    }
    let speaker = sound::open(desk.clone());
    let el = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => return sorry(format!("There is no way to open a window here.\n{e}"), check.is_some()),
    };
    el.set_control_flow(ControlFlow::Poll);
    let app = App::with_mods(store, desk, store::beside());
    let now = Instant::now();
    let mut shell = Shell { full: app.set.full, app, view: None, last: now, look: None, looks: Vec::new(), wheel: 0.0, sound: speaker.is_some(), check, born: now, work: Vec::new(), painters: Vec::new(), beat: Beat::new(), led: led(&el), hidden: false, broken: false };
    if let Err(e) = el.run_app(&mut shell) {
        sorry(format!("The window closed unexpectedly.\n{e}"), check.is_some());
    }
    drop(speaker);
}

/// Does the window system say when to draw the next picture? Wayland does, elsewhere we keep time.
fn led(_el: &EventLoop<()>) -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use winit::platform::wayland::EventLoopExtWayland;
        _el.is_wayland()
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    false
}

/// What pictures are painted on.
enum Sheet {
    /// By a graphics card.
    Card(Box<gpu::paint::Easel>),
    /// By the processor.
    Plain(softbuffer::Surface<Arc<Window>, Arc<Window>>),
}

struct Shell {
    app: App,
    view: Option<(Arc<Window>, Sheet)>,
    last: Instant,
    full: bool,
    /// The pointer on show, and all those drawn so far, by kind and scale.
    look: Option<(Pointer, u32)>,
    looks: Vec<((Pointer, u32), CustomCursor)>,
    wheel: f32,
    sound: bool,
    check: Option<f32>,
    born: Instant,
    /// How long each picture took, and whether the card painted it.
    work: Vec<(bool, f32)>,
    /// The cards that did.
    painters: Vec<String>,
    beat: Beat,
    /// The window system tells us when to draw.
    led: bool,
    /// Other windows cover this one.
    hidden: bool,
    /// The graphics card has failed us. Not again today.
    broken: bool,
}

/// Large enough to play, but never larger than the screen has room for.
fn roomy(el: &ActiveEventLoop) -> LogicalSize<f64> {
    let (w, h) = (1280.0, 720.0);
    let screen = el.primary_monitor().or_else(|| el.available_monitors().next());
    let room = screen.map(|m| m.size().to_logical::<f64>(m.scale_factor())).filter(|s| s.width >= 480.0 && s.height >= 270.0);
    let k = room.map_or(1.0, |s| (s.width * 0.9 / w).min(s.height * 0.85 / h).min(1.0));
    LogicalSize::new((w * k).round(), (h * k).round())
}

/// Let the system show a folder. Nobody has to wait for that. False if there is nothing that could.
fn show_folder(dir: &Path) -> bool {
    let how = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let mut cmd = std::process::Command::new(how);
    cmd.arg(dir).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    let Ok(mut child) = cmd.spawn() else { return false };
    // Somebody has to see it off, or it stays around as a ghost.
    let _ = std::thread::Builder::new().spawn(move || drop(child.wait()));
    true
}

fn rgba(s: &Sprite, k: u32) -> (Vec<u8>, u32, u32) {
    let (w, h) = (s.w as u32 * k, s.h as u32 * k);
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let c = s.get((x / k) as i32, (y / k) as i32);
            px.extend(if c == 0 { [0; 4] } else { [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255] });
        }
    }
    (px, w, h)
}

impl Shell {
    fn open(&self, el: &ActiveEventLoop) -> Result<(Arc<Window>, Sheet), Box<dyn std::error::Error>> {
        let (px, w, h) = rgba(&logo::icon(64), 1);
        let how = Window::default_attributes()
            .with_title("SQUASHBOX")
            .with_inner_size(roomy(el))
            .with_min_inner_size(LogicalSize::new(480.0, 270.0))
            .with_window_icon(Icon::from_rgba(px, w, h).ok())
            .with_fullscreen(self.full.then_some(Fullscreen::Borderless(None)));
        // The name under which desktops look for its icon.
        #[cfg(all(unix, not(target_os = "macos")))]
        let how = winit::platform::x11::WindowAttributesExtX11::with_name(how, "squashbox", "squashbox");
        let win = Arc::new(el.create_window(how)?);
        mill::hire(None);
        if self.wants_card() {
            if let Some(e) = gpu::paint::Easel::new(Some(win.clone().into())) {
                if let Some(p) = gpu::flow::Pump::new(e.card.clone()) {
                    mill::hire(Some(Box::new(p)));
                }
                if e.card.ok() {
                    return Ok((win, Sheet::Card(Box::new(e))));
                }
                mill::hire(None);
            }
        }
        let ctx = softbuffer::Context::new(win.clone())?;
        let surface = softbuffer::Surface::new(&ctx, win.clone())?;
        Ok((win, Sheet::Plain(surface)))
    }

    fn wants_card(&self) -> bool {
        self.app.set.card && !self.broken
    }

    /// Start over with a new window in the place of the old one. Once a card has painted in a
    /// window, nobody else can be sure to be seen in there.
    fn reopen(&mut self, el: &ActiveEventLoop) {
        let Some((old, sheet)) = self.view.take() else { return };
        let (size, at, big) = (old.inner_size(), old.outer_position().ok(), old.is_maximized());
        drop(sheet);
        match self.open(el) {
            Ok(v) => {
                if !self.full {
                    if let Some(p) = at.filter(|_| !big) {
                        v.0.set_outer_position(p);
                        let _ = v.0.request_inner_size(size);
                    }
                    v.0.set_maximized(big);
                }
                v.0.focus_window();
                self.view = Some(v);
                self.look = None;
            }
            Err(e) => {
                sorry(format!("The window could not be opened.\n{e}"), self.check.is_some());
                el.exit();
            }
        }
    }

    fn draw(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        let wants = self.wants_card();
        let Some((win, sheet)) = &mut self.view else { return };
        let size = win.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
        let mut again = false;
        match sheet {
            Sheet::Card(easel) => {
                win.pre_present_notify();
                self.app.frame_on(w.get() as usize, h.get() as usize, dt, Paper::Brush(&mut **easel));
                self.broken |= !easel.card.ok();
                again = self.broken || !self.app.set.card;
            }
            Sheet::Plain(surface) => {
                if surface.resize(w, h).is_ok() {
                    if let Ok(mut buf) = surface.buffer_mut() {
                        self.app.frame(w.get() as usize, h.get() as usize, dt, &mut buf);
                        win.pre_present_notify();
                        let _ = buf.present();
                    }
                }
                // Only when somebody has just switched it on: not every computer has a card.
                again |= !wants && self.app.set.card && !self.broken;
            }
        }
        if self.app.set.full != self.full {
            self.full = self.app.set.full;
            win.set_fullscreen(self.full.then_some(Fullscreen::Borderless(None)));
        }
        self.dress(el);
        if let Some(dir) = self.app.open.take().filter(|d| !show_folder(d)) {
            self.app.point_to(&dir);
        }
        if self.check.is_some() {
            let card = match &self.view {
                Some((_, Sheet::Card(e))) => Some(e.card.name.clone()),
                _ => None,
            };
            self.work.push((card.is_some(), now.elapsed().as_secs_f32() * 1000.0));
            if let Some(c) = card.filter(|c| !self.painters.contains(c)) {
                self.painters.push(c);
            }
            if self.work.len() == 30 {
                self.app.visit(0);
            }
            // The second half is for the processor, so both get their turn.
            if self.check.is_some_and(|s| self.born.elapsed().as_secs_f32() > s * 0.5) {
                self.app.set.card = false;
            }
        }
        if self.app.quit {
            return el.exit();
        }
        if again {
            self.reopen(el);
        }
        if !self.led {
            let hz = || self.view.as_ref()?.0.current_monitor()?.refresh_rate_millihertz();
            self.beat.wait(hz, Duration::from_millis(250));
        }
    }

    /// Show the pointer that fits what is under it.
    fn dress(&mut self, el: &ActiveEventLoop) {
        let Some((win, _)) = &self.view else { return };
        let size = win.inner_size();
        let k = self.app.scale(size.width as usize, size.height as usize) as u32;
        let want = (self.app.pointer(), k);
        if self.look == Some(want) {
            return;
        }
        self.look = Some(want);
        let mut found = self.looks.iter().find(|l| l.0 == want).map(|l| l.1.clone());
        if found.is_none() {
            let (s, (hx, hy)) = pointer_art(want.0);
            let (px, w, h) = rgba(&s, k);
            if let Ok(src) = CustomCursor::from_rgba(px, w as u16, h as u16, (hx as u32 * k) as u16, (hy as u32 * k) as u16) {
                let c = el.create_custom_cursor(src);
                self.looks.push((want, c.clone()));
                found = Some(c);
            }
        }
        if let Some(c) = found {
            win.set_cursor(c);
        }
    }

    /// The end of `--check`: say how it went.
    fn report(&mut self, el: &ActiveEventLoop) {
        self.check = None;
        el.exit();
        let (n, took) = (self.work.len(), self.born.elapsed().as_secs_f32());
        // The first frames include opening the window and the title scene.
        let w = self.work.split_off(60.min(n));
        let size = self.view.as_ref().map(|v| v.0.inner_size()).unwrap_or_default();
        println!("window {}x{}, {n} frames in {took:.1} s, sound {}", size.width, size.height, if self.sound { "on" } else { "missing" });
        if cfg!(all(unix, not(target_os = "macos"))) {
            println!("window system: {}", if self.led { "Wayland" } else { "X11" });
        }
        if w.is_empty() {
            println!("too few frames to say how long one takes. Is the screen asleep?");
        }
        if self.painters.is_empty() {
            println!("no graphics card to paint with");
        }
        for card in [true, false] {
            let mut t: Vec<f32> = w.iter().filter(|x| x.0 == card).map(|x| x.1).collect();
            t.sort_by(f32::total_cmp);
            if let k @ 1.. = t.len() {
                let who = if card { self.painters.join(", ") } else { "the processor".into() };
                println!("painted by {who}: {k} frames, {:.2} ms of work typical, {:.2} ms at the 99th percentile", t[k / 2], t[(k - 1) * 99 / 100]);
            }
        }
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.view.is_none() {
            match self.open(el) {
                Ok(v) => self.view = Some(v),
                Err(e) => {
                    sorry(format!("The window could not be opened.\n{e}"), self.check.is_some());
                    el.exit();
                }
            }
        }
    }

    /// Also comes when the system ends the program, such as with Cmd+Q on a Mac.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.app.farewell();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        let app = &mut self.app;
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Occluded(yes) => self.hidden = yes,
            WindowEvent::RedrawRequested => self.draw(el),
            WindowEvent::Focused(false) => app.unfocus(),
            WindowEvent::CursorMoved { position, .. } => app.pointer_moved(position.x as f32, position.y as f32),
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button {
                    MouseButton::Left => Button::Left,
                    MouseButton::Right => Button::Right,
                    MouseButton::Middle => Button::Middle,
                    _ => return,
                };
                app.button(b, state == ElementState::Pressed);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.0,
                };
                let whole = self.wheel.trunc();
                self.wheel -= whole;
                app.wheel(whole as i32);
            }
            WindowEvent::DroppedFile(path) => app.dropped(&path),
            WindowEvent::KeyboardInput { event, .. } => {
                let down = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(c) = event.physical_key {
                    if let Some(k) = key(c) {
                        app.key(k, down, event.repeat);
                    }
                }
                if let (true, Some(t)) = (down, &event.text) {
                    let s: String = t.chars().filter(|c| !c.is_control()).collect();
                    app.text(&s);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.check.is_some_and(|s| self.born.elapsed().as_secs_f32() > s) {
            return self.report(el);
        }
        let Some((win, _)) = &self.view else { return };
        if self.led {
            // The next picture is due when the screen asks for it, and it only asks if it can be seen.
            win.request_redraw();
            if self.last.elapsed() > Duration::from_millis(500) {
                self.app.hush();
            }
            return el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(100)));
        }
        let away = self.hidden || win.is_minimized() == Some(true) || win.inner_size().width == 0;
        if !away && !self.beat.asleep {
            return win.request_redraw();
        }
        // Nobody is looking: stop the clock, be quiet and let the computer rest.
        self.app.hush();
        let nap = Duration::from_millis(40);
        if self.beat.asleep {
            self.beat.wait(|| None, nap);
        } else {
            std::thread::sleep(nap);
        }
        self.last = Instant::now();
    }
}

/// Keeps time with the screen, so frames are neither torn nor wasted.
///
/// The waiting is done by a thread of its own: while the screen is asleep it doesn't end, and the
/// game must not hang with it.
struct Beat {
    ask: Sender<()>,
    tick: Receiver<bool>,
    /// Asked, but not answered yet.
    due: bool,
    /// The screen has stopped taking pictures.
    asleep: bool,
    /// When the next picture is due, where only the clock can tell.
    next: Instant,
    /// The time from one picture to the next, and when that was looked up.
    pace: (Duration, Option<Instant>),
}

impl Beat {
    fn new() -> Beat {
        let ((ask, asked), (tell, tick)) = (channel(), channel());
        std::thread::spawn(move || while asked.recv().is_ok() && tell.send(flush()).is_ok() {});
        Beat { ask, tick, due: false, asleep: false, next: Instant::now(), pace: (Duration::from_micros(16_667), None) }
    }

    /// Wait until the screen has taken a picture, or until patience runs out. `hz` looks up how many
    /// pictures it takes in a thousand seconds.
    fn wait(&mut self, hz: impl FnOnce() -> Option<u32>, patience: Duration) {
        if !self.due {
            self.due = self.ask.send(()).is_ok();
        }
        let seen = match self.tick.recv_timeout(patience) {
            Err(RecvTimeoutError::Timeout) => {
                self.asleep = true;
                return;
            }
            Err(RecvTimeoutError::Disconnected) => false,
            Ok(seen) => seen,
        };
        (self.due, self.asleep) = (false, false);
        if !seen {
            let now = Instant::now();
            if self.pace.1.is_none_or(|t| now - t > Duration::from_secs(1)) {
                let hz = hz().unwrap_or(60_000).clamp(30_000, 500_000);
                self.pace = (Duration::from_secs_f64(1000.0 / hz as f64), Some(now));
            }
            // Count on from the last one instead of from now, or it would get later every time.
            self.next = (self.next + self.pace.0).max(now);
            std::thread::sleep(self.next - now);
        }
    }
}

/// Blocks until the screen takes the next picture. False where there is no asking.
fn flush() -> bool {
    #[cfg(windows)]
    {
        #[link(name = "dwmapi", kind = "raw-dylib")]
        extern "system" {
            fn DwmFlush() -> i32;
        }
        // Safety: takes nothing and only waits for the compositor.
        unsafe { DwmFlush() == 0 }
    }
    #[cfg(not(windows))]
    false
}

fn key(c: KeyCode) -> Option<Key> {
    // What is Ctrl elsewhere is Cmd on a Mac.
    if cfg!(target_os = "macos") && matches!(c, KeyCode::SuperLeft | KeyCode::SuperRight) {
        return Some(Key::Ctrl);
    }
    macro_rules! table {
        ($($a:ident $b:ident),* $(,)?) => { match c { $(KeyCode::$a => Some(Key::$b),)* _ => None } };
    }
    table! {
        KeyA A, KeyB B, KeyC C, KeyD D, KeyE E, KeyF F, KeyG G, KeyH H, KeyI I, KeyJ J, KeyK K, KeyL L, KeyM M,
        KeyN N, KeyO O, KeyP P, KeyQ Q, KeyR R, KeyS S, KeyT T, KeyU U, KeyV V, KeyW W, KeyX X, KeyY Y, KeyZ Z,
        Digit0 N0, Digit1 N1, Digit2 N2, Digit3 N3, Digit4 N4, Digit5 N5, Digit6 N6, Digit7 N7, Digit8 N8, Digit9 N9,
        Minus Minus, Equal Equals, Period Dot, Space Space, Tab Tab, Escape Esc, Enter Enter, NumpadEnter Enter,
        Backspace Back, Delete Delete, ArrowLeft Left, ArrowRight Right, ArrowUp Up, ArrowDown Down,
        F3 F3, F5 F5, F9 F9, F11 F11, F12 F12, ShiftLeft Shift, ShiftRight Shift, ControlLeft Ctrl, ControlRight Ctrl,
        Home Home, End End,
    }
}

/// FreeBSD only shares memory under names that begin with a slash. `softbuffer` 0.4 leaves it out,
/// and then every picture has to squeeze through a socket, which takes three times as long. These
/// stand in for the functions of the system, add what is missing and pass it on.
#[cfg(target_os = "freebsd")]
mod shared_memory {
    use std::ffi::{c_char, c_int, c_void, CStr, CString};

    extern "C" {
        fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    /// Look in the libraries that come after this program.
    const NEXT: *mut c_void = -1isize as *mut c_void;

    /// Safety: `name` has to be a C string, or the number 1, which asks for memory without a name.
    unsafe fn slashed(name: *const c_char) -> Option<CString> {
        if name as usize <= 1 || *name == b'/' as c_char {
            return None;
        }
        CString::new([b"/", CStr::from_ptr(name).to_bytes()].concat()).ok()
    }

    #[no_mangle]
    unsafe extern "C" fn shm_open(name: *const c_char, flags: c_int, mode: u16) -> c_int {
        let f = dlsym(NEXT, c"shm_open".as_ptr());
        if f.is_null() {
            return -1;
        }
        let f: unsafe extern "C" fn(*const c_char, c_int, u16) -> c_int = std::mem::transmute(f);
        let full = slashed(name);
        f(full.as_ref().map_or(name, |s| s.as_ptr()), flags, mode)
    }

    #[no_mangle]
    unsafe extern "C" fn shm_unlink(name: *const c_char) -> c_int {
        let f = dlsym(NEXT, c"shm_unlink".as_ptr());
        if f.is_null() {
            return -1;
        }
        let f: unsafe extern "C" fn(*const c_char) -> c_int = std::mem::transmute(f);
        let full = slashed(name);
        f(full.as_ref().map_or(name, |s| s.as_ptr()))
    }
}
