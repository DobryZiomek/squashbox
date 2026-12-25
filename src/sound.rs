//! The way from the mixer to the loudspeaker.
//!
//! Windows and macOS go through `cpal`. Linux and FreeBSD need no library to build: FreeBSD takes
//! samples through a plain device file, and the sound library of Linux is looked up when the game
//! starts, so that it also runs where there is none.

use squashbox_core::audio::{Mixer, SharedDesk};

/// Plays for as long as it is kept.
pub struct Speaker {
    _line: line::Line,
}

/// Start playing whatever is on the desk. `None` if this computer has nothing to play it on.
pub fn open(desk: SharedDesk) -> Option<Speaker> {
    line::open(Mixer::new(desk)).map(|l| Speaker { _line: l })
}

#[cfg(any(windows, target_os = "macos"))]
mod line {
    use super::Mixer;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{BufferSize, Device, OutputCallbackInfo, StreamConfig};

    pub type Line = cpal::Stream;

    pub fn open(mixer: Mixer) -> Option<Line> {
        use cpal::SampleFormat as F;
        let dev = cpal::default_host().default_output_device()?;
        let c = dev.default_output_config().ok()?;
        let conf = StreamConfig { buffer_size: BufferSize::Default, ..c.config() };
        let stream = match c.sample_format() {
            F::F32 => voice::<f32>(&dev, conf, mixer),
            F::I16 => voice::<i16>(&dev, conf, mixer),
            F::I32 => voice::<i32>(&dev, conf, mixer),
            F::U16 => voice::<u16>(&dev, conf, mixer),
            _ => None,
        }?;
        stream.play().ok()?;
        Some(stream)
    }

    /// `cpal` asks for this when it stops recording what others play. The game never does, and Macs
    /// before macOS 14.2 don't have it and would refuse to start a program that wants it.
    #[cfg(target_os = "macos")]
    #[no_mangle]
    extern "C" fn AudioHardwareDestroyProcessTap(_: u32) -> i32 {
        0
    }

    fn voice<T: cpal::SizedSample + cpal::FromSample<f32>>(dev: &Device, conf: StreamConfig, mut mixer: Mixer) -> Option<Line> {
        let (ch, rate) = (conf.channels as usize, conf.sample_rate as f32);
        let mut both: Vec<f32> = Vec::new();
        let fill = move |out: &mut [T], _: &OutputCallbackInfo| {
            both.clear();
            both.resize(out.len() / ch * 2, 0.0);
            mixer.fill(&mut both, rate);
            for (frame, s) in out.chunks_exact_mut(ch).zip(both.chunks_exact(2)) {
                if ch == 1 {
                    frame[0] = T::from_sample((s[0] + s[1]) * 0.5);
                    continue;
                }
                for (i, x) in frame.iter_mut().enumerate() {
                    *x = T::from_sample(if i < 2 { s[i] } else { 0.0 });
                }
            }
        };
        dev.build_output_stream(conf, fill, |e| eprintln!("sound: {e}"), None).ok()
    }
}

/// A thread that keeps the sound card fed.
#[cfg(not(any(windows, target_os = "macos")))]
mod line {
    use super::Mixer;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::Arc;
    use std::time::Duration;

    const RATE: u32 = 48_000;
    /// Frames handed over at a time, about a hundredth of a second.
    const CHUNK: usize = 512;

    pub struct Line {
        over: Arc<AtomicBool>,
    }

    impl Drop for Line {
        fn drop(&mut self) {
            self.over.store(true, Relaxed);
        }
    }

    pub fn open(mut mixer: Mixer) -> Option<Line> {
        let mut card = card::Card::open(RATE)?;
        let over = Arc::new(AtomicBool::new(false));
        let done = over.clone();
        let feed = move || {
            let mut both = vec![0.0f32; CHUNK * 2];
            let mut out = vec![0i16; CHUNK * 2];
            while !done.load(Relaxed) {
                mixer.fill(&mut both, card.rate as f32);
                for (o, s) in out.iter_mut().zip(&both) {
                    *o = (s.clamp(-1.0, 1.0) * 32_767.0) as i16;
                }
                if !card.play(&out) {
                    // Unplugged, or taken away. Maybe there is another one, or it comes back.
                    std::thread::sleep(Duration::from_millis(500));
                    if let Some(c) = card::Card::open(RATE) {
                        card = c;
                    }
                }
            }
        };
        std::thread::Builder::new().name("sound".into()).spawn(feed).ok()?;
        Some(Line { over })
    }

    /// FreeBSD: a device file that eats samples, and a few settings.
    #[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
    mod card {
        use std::ffi::{c_int, c_ulong};
        use std::fs::{File, OpenOptions};
        use std::io::Write;
        use std::os::fd::AsRawFd;

        extern "C" {
            fn ioctl(fd: c_int, what: c_ulong, ...) -> c_int;
        }

        // From <sys/soundcard.h>. Each takes a number and puts back what it made of it.
        const SPEED: c_ulong = 0xc004_5002;
        const FORMAT: c_ulong = 0xc004_5005;
        const CHANNELS: c_ulong = 0xc004_5006;
        const FRAGMENT: c_ulong = 0xc004_500a;
        /// Signed 16-bit samples in the order this processor likes.
        const S16: c_int = if cfg!(target_endian = "little") { 0x10 } else { 0x20 };

        pub struct Card {
            dev: File,
            pub rate: u32,
        }

        impl Card {
            pub fn open(rate: u32) -> Option<Card> {
                let dev = OpenOptions::new().write(true).open("/dev/dsp").ok()?;
                let set = |what: c_ulong, to: c_int| {
                    let mut x = to;
                    // Safety: every one of these reads and writes a single number.
                    (unsafe { ioctl(dev.as_raw_fd(), what, &mut x as *mut c_int) } >= 0).then_some(x)
                };
                // Four pieces of 2048 bytes: a twentieth of a second in all. Just a wish.
                set(FRAGMENT, 4 << 16 | 11);
                if set(FORMAT, S16)? != S16 || set(CHANNELS, 2)? != 2 {
                    return None;
                }
                let rate = set(SPEED, rate as c_int)?;
                (rate >= 8000).then_some(Card { dev, rate: rate as u32 })
            }

            /// Hand over some samples, and wait until there is room for them.
            pub fn play(&mut self, s: &[i16]) -> bool {
                // Safety: any sample is two valid bytes.
                let bytes = unsafe { std::slice::from_raw_parts(s.as_ptr().cast::<u8>(), s.len() * 2) };
                self.dev.write_all(bytes).is_ok()
            }
        }
    }

    /// Linux: ALSA, which also leads to PipeWire and PulseAudio where those are in charge.
    #[cfg(not(any(target_os = "freebsd", target_os = "dragonfly")))]
    mod card {
        use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr};
        use std::ptr::null_mut;

        extern "C" {
            fn dlopen(name: *const c_char, how: c_int) -> *mut c_void;
            fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
        }
        const NOW: c_int = 2;

        /// Just as much of <alsa/pcm.h> as it takes to play something.
        #[derive(Clone, Copy)]
        struct Alsa {
            open: unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int,
            nonblock: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
            set_params: unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int,
            writei: unsafe extern "C" fn(*mut c_void, *const c_void, c_ulong) -> c_long,
            recover: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int,
            close: unsafe extern "C" fn(*mut c_void) -> c_int,
        }

        const PLAYBACK: c_int = 0;
        const DONT_WAIT: c_int = 1;
        const S16: c_int = if cfg!(target_endian = "little") { 2 } else { 3 };
        const INTERLEAVED: c_int = 3;

        impl Alsa {
            fn find() -> Option<Alsa> {
                // Safety: the names are what the library calls them, and the types above are theirs.
                // It is never unloaded, so the functions stay where they are.
                unsafe {
                    let lib = dlopen(c"libasound.so.2".as_ptr(), NOW);
                    if lib.is_null() {
                        return None;
                    }
                    macro_rules! find {
                        ($name:literal) => {{
                            let f = dlsym(lib, CStr::as_ptr($name));
                            if f.is_null() {
                                return None;
                            }
                            std::mem::transmute(f)
                        }};
                    }
                    Some(Alsa {
                        open: find!(c"snd_pcm_open"),
                        nonblock: find!(c"snd_pcm_nonblock"),
                        set_params: find!(c"snd_pcm_set_params"),
                        writei: find!(c"snd_pcm_writei"),
                        recover: find!(c"snd_pcm_recover"),
                        close: find!(c"snd_pcm_close"),
                    })
                }
            }
        }

        pub struct Card {
            alsa: Alsa,
            pcm: *mut c_void,
            pub rate: u32,
        }

        // Safety: it is only ever used by the thread it was given to.
        unsafe impl Send for Card {}

        impl Drop for Card {
            fn drop(&mut self) {
                // Safety: open until now, and not used again.
                unsafe { (self.alsa.close)(self.pcm) };
            }
        }

        impl Card {
            pub fn open(rate: u32) -> Option<Card> {
                let alsa = Alsa::find()?;
                let mut pcm = null_mut();
                // Safety: `pcm` is only used if opening it worked, and is closed again by `Drop`.
                unsafe {
                    // Don't wait if somebody else has it to themselves, but do wait while playing.
                    if (alsa.open)(&mut pcm, c"default".as_ptr(), PLAYBACK, DONT_WAIT) < 0 {
                        return None;
                    }
                    let card = Card { alsa, pcm, rate };
                    let ok = (alsa.nonblock)(pcm, 0) >= 0 && (alsa.set_params)(pcm, S16, INTERLEAVED, 2, rate, 1, 50_000) >= 0;
                    ok.then_some(card)
                }
            }

            /// Hand over some samples, and wait until there is room for them.
            pub fn play(&mut self, s: &[i16]) -> bool {
                let (mut at, mut trouble) = (0, 0);
                while at < s.len() {
                    let rest = &s[at..];
                    // Safety: two samples make a frame, and it takes no more than it is told.
                    let n = unsafe { (self.alsa.writei)(self.pcm, rest.as_ptr().cast(), (rest.len() / 2) as c_ulong) };
                    if n > 0 {
                        at += n as usize * 2;
                        continue;
                    }
                    // It ran dry, or the computer was asleep. Safety: just resets the device.
                    trouble += 1;
                    if trouble > 5 || unsafe { (self.alsa.recover)(self.pcm, n as c_int, 1) } < 0 {
                        return false;
                    }
                }
                true
            }
        }
    }
}
