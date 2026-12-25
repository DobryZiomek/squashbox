//! PNG files: writing them for screenshots and the program's own icon, reading them for mods.

use super::pix::Sprite;
use crate::zip::{crc, deflate, inflate};

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend((body.len() as u32).to_be_bytes());
    out.extend(kind);
    out.extend(body);
    out.extend((!crc(body, crc(kind, !0))).to_be_bytes());
}

/// `raw` holds the rows of the picture, each with a zero in front.
fn wrap(w: usize, h: usize, clear: bool, raw: &[u8]) -> Vec<u8> {
    let mut z = vec![0x78, 0x01];
    z.extend(deflate(raw));
    let (mut a, mut b) = (1u32, 0u32);
    for part in raw.chunks(5000) {
        for &x in part {
            a += x as u32;
            b += a;
        }
        (a, b) = (a % 65521, b % 65521);
    }
    z.extend((b << 16 | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut head = Vec::new();
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([8, if clear { 6 } else { 2 }, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// Encode 0x00RRGGBB pixels.
pub fn encode(w: usize, h: usize, px: &[u32]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for row in px.chunks(w).take(h) {
        raw.push(0);
        for &c in row {
            raw.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        }
    }
    wrap(w, h, false, &raw)
}

/// Save a picture, enlarged `k` times.
pub fn save(path: &str, w: usize, h: usize, px: &[u32], k: usize) -> std::io::Result<()> {
    let mut big = Vec::with_capacity(w * h * k * k);
    for row in px.chunks(w).take(h) {
        let wide: Vec<u32> = row.iter().flat_map(|&c| std::iter::repeat_n(c & 0xff_ffff, k)).collect();
        for _ in 0..k {
            big.extend(&wide);
        }
    }
    std::fs::write(path, encode(w * k, h * k, &big))
}

/// Encode a sprite, leaving out what is behind it.
pub fn cutout(s: &Sprite) -> Vec<u8> {
    let mut raw = Vec::with_capacity(s.col.len() * 4 + s.h as usize);
    for row in s.col.chunks(s.w as usize) {
        raw.push(0);
        for &c in row {
            raw.extend(if c == 0 { [0; 4] } else { [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255] });
        }
    }
    wrap(s.w as usize, s.h as usize, true, &raw)
}

/// A picture from a file: 0xAARRGGBB, row by row from the top.
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

/// Rows and columns of the seven passes in which an interlaced picture comes: first column, first
/// row, and how far it is to the next ones.
const LACE: [(usize, usize, usize, usize); 7] = [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)];

/// Read a PNG file, whoever wrote it. The error finishes a sentence that starts with its name.
pub fn decode(f: &[u8]) -> Result<Picture, &'static str> {
    const BAD: &str = "is damaged";
    if !f.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("is not a PNG picture");
    }
    let num = |i: usize| f.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let (mut head, mut colours, mut clear, mut z) = (&[][..], &[][..], &[][..], Vec::new());
    let mut at = 8;
    while let (Some(n), Some(kind)) = (num(at), f.get(at + 4..at + 8)) {
        let body = f.get(at + 8..(at + 8).saturating_add(n)).ok_or(BAD)?;
        match kind {
            b"IHDR" => head = body,
            b"PLTE" => colours = body,
            b"tRNS" => clear = body,
            b"IDAT" => z.extend(body),
            b"IEND" => break,
            _ => {}
        }
        at += n + 12;
    }
    let head: &[u8; 13] = head.try_into().map_err(|_| BAD)?;
    let size = |i: usize| u32::from_be_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]) as usize;
    let (w, h, depth, kind) = (size(0), size(4), head[8] as usize, head[9]);
    if w == 0 || h == 0 {
        return Err(BAD);
    }
    if w > 8192 || h > 8192 || w * h > 1 << 22 {
        return Err("is too large");
    }
    let per = match (kind, depth) {
        (0, 1 | 2 | 4 | 8 | 16) | (3, 1 | 2 | 4 | 8) => 1,
        (4, 8 | 16) => 2,
        (2, 8 | 16) => 3,
        (6, 8 | 16) => 4,
        _ => return Err(BAD),
    };
    let passes = if head[12] == 1 { &LACE[..] } else { &[(0, 0, 1, 1)] };
    // Columns, rows and bytes in a row of one pass.
    let span = |&(x, y, dx, dy): &(usize, usize, usize, usize)| {
        let (n, m) = (w.saturating_sub(x).div_ceil(dx), h.saturating_sub(y).div_ceil(dy));
        (n, if n == 0 { 0 } else { m }, (n * per * depth).div_ceil(8))
    };
    let full: usize = passes.iter().map(|p| span(p).1 * (span(p).2 + 1)).sum();
    let mut raw = inflate(z.get(2..).ok_or(BAD)?, full + 1024).filter(|r| r.len() >= full).ok_or(BAD)?;

    let mut px = vec![0u32; w * h];
    let mut rest = &mut raw[..];
    // Which value of a grey or plain colour picture means "nothing here".
    let hole = |i: usize| clear.get(i * 2..i * 2 + 2).map(|b| u16::from_be_bytes([b[0], b[1]]) as u32);
    for p in passes {
        let (n, m, row) = span(p);
        let (part, more) = std::mem::take(&mut rest).split_at_mut(m * (row + 1));
        rest = more;
        if m == 0 {
            continue;
        }
        unfilter(part, row, (per * depth).div_ceil(8)).ok_or(BAD)?;
        for (j, line) in part.chunks(row + 1).enumerate() {
            let line = &line[1..];
            let get = |i: usize| match depth {
                8 => line[i] as u32,
                16 => (line[i * 2] as u32) << 8 | line[i * 2 + 1] as u32,
                d => (line[i * d / 8] >> (8 - d - i * d % 8)) as u32 & ((1 << d) - 1),
            };
            // To the range 0 to 255.
            let byte = |v: u32| if depth == 16 { v >> 8 } else { v * 255 / ((1 << depth) - 1) };
            for i in 0..n {
                let s = i * per;
                let (r, g, b, a) = match kind {
                    3 => {
                        let k = get(s) as usize;
                        let c = colours.get(k * 3..k * 3 + 3).ok_or(BAD)?;
                        (c[0] as u32, c[1] as u32, c[2] as u32, clear.get(k).map_or(255, |&a| a as u32))
                    }
                    0 | 4 => {
                        let v = get(s);
                        let a = if kind == 4 { byte(get(s + 1)) } else if hole(0) == Some(v) { 0 } else { 255 };
                        (byte(v), byte(v), byte(v), a)
                    }
                    _ => {
                        let (r, g, b) = (get(s), get(s + 1), get(s + 2));
                        let gone = kind == 2 && [r, g, b].iter().enumerate().all(|(i, &v)| hole(i) == Some(v));
                        (byte(r), byte(g), byte(b), if kind == 6 { byte(get(s + 3)) } else if gone { 0 } else { 255 })
                    }
                };
                px[(p.1 + j * p.3) * w + p.0 + i * p.2] = a << 24 | r << 16 | g << 8 | b;
            }
        }
    }
    Ok(Picture { w, h, px })
}

/// Rows are stored as differences to what is left of them or above. `back` = bytes in a pixel.
fn unfilter(part: &mut [u8], row: usize, back: usize) -> Option<()> {
    let mut above = vec![0u8; row];
    for line in part.chunks_mut(row + 1) {
        let (how, line) = line.split_first_mut()?;
        for i in 0..row {
            let left = if i >= back { line[i - back] } else { 0 };
            let up = above[i];
            let guess = match how {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => {
                    let corner = if i >= back { above[i - back] } else { 0 };
                    let (a, b, c) = (left as i32, up as i32, corner as i32);
                    let (da, db, dc) = ((b - c).abs(), (a - c).abs(), (a + b - 2 * c).abs());
                    if da <= db && da <= dc { left } else if db <= dc { up } else { corner }
                }
                _ => return None,
            };
            line[i] = line[i].wrapping_add(guess);
        }
        above.copy_from_slice(line);
    }
    Some(())
}

/// An icon file for macOS: PNG files in a row, each with the name of its size in front.
pub fn icns(pics: &[(&[u8; 4], Sprite)]) -> Vec<u8> {
    let mut parts = Vec::new();
    for (name, s) in pics {
        let body = cutout(s);
        parts.extend(*name);
        parts.extend((body.len() as u32 + 8).to_be_bytes());
        parts.extend(body);
    }
    [&b"icns"[..], &(parts.len() as u32 + 8).to_be_bytes(), &parts].concat()
}

/// A Windows icon file from square pictures of different sizes.
pub fn icon(pics: &[Sprite]) -> Vec<u8> {
    let bgra = |c: u32| if c == 0 { [0; 4] } else { [c as u8, (c >> 8) as u8, (c >> 16) as u8, 255] };
    let bodies: Vec<Vec<u8>> = pics
        .iter()
        .map(|s| {
            let n = s.w as usize;
            if n >= 256 {
                return cutout(s);
            }
            // A bitmap header that counts the height twice: once for the picture, bottom row
            // first, and once for a mask nobody has looked at since transparency was invented.
            let mask = n.div_ceil(32) * 4 * n;
            let mut v = Vec::new();
            for x in [40, n as u32, n as u32 * 2, 1 | 32 << 16, 0, (n * n * 4 + mask) as u32, 0, 0, 0, 0] {
                v.extend(x.to_le_bytes());
            }
            v.extend(s.col.chunks(n).rev().flatten().flat_map(|&c| bgra(c)));
            v.resize(v.len() + mask, 0);
            v
        })
        .collect();
    let mut out = vec![0, 0, 1, 0, pics.len() as u8, 0];
    let mut at = 6 + 16 * pics.len();
    for (s, b) in pics.iter().zip(&bodies) {
        out.extend([s.w as u8, s.h as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((b.len() as u32).to_le_bytes());
        out.extend((at as u32).to_le_bytes());
        at += b.len();
    }
    out.extend(bodies.concat());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Rng;

    macro_rules! file {
        ($f:literal) => {
            ($f, &include_bytes!(concat!("../../assets/test/", $f))[..])
        };
    }

    /// The same picture as other programs save it: 13 x 9 pixels, a formula in each channel.
    #[test]
    fn reads_every_kind_of_png() {
        let grey = |v: usize| (v << 16 | v << 8 | v) as u32;
        let solid = |c: u32| c | 0xff00_0000;
        type At = fn(usize, usize) -> u32;
        let colour: At = |x, y| (x * 19 << 16 | y * 28 << 8 | x * y * 7 % 256) as u32;
        let table = |k: usize| (k * 17) << 16 | (255 - k * 17) << 8 | (k * 9);
        for ((file, data), want) in [
            (file!("rgba.png"), &(|x, y| if (x + y) % 5 == 0 { 0 } else { solid(colour(x, y)) }) as &dyn Fn(usize, usize) -> u32),
            (file!("rgba_laced.png"), &|x, y| if (x + y) % 5 == 0 { 0 } else { solid(colour(x, y)) }),
            (file!("rgb.png"), &|x, y| solid(colour(x, y))),
            (file!("palette8.png"), &|x, y| if x + 2 * y == 3 { 0 } else { let k = x + 2 * y; solid((k * 6 << 16 | (255 - k * 6) << 8 | k * 5) as u32) }),
            (file!("palette4.png"), &|x, y| if (x + 2 * y) % 16 == 3 { 0 } else { solid(table((x + 2 * y) % 16) as u32) }),
            (file!("grey1.png"), &|x, y| solid(if x * y % 3 == 0 { 0xff_ffff } else { 0 })),
            (file!("grey8.png"), &|x, y| solid(grey((y * 13 + x) * 2 % 256))),
            (file!("grey16.png"), &|x, y| solid(grey((y * 13 + x) * 300 >> 8))),
        ] {
            let p = decode(data).unwrap_or_else(|e| panic!("{file} {e}"));
            assert_eq!((p.w, p.h), (13, 9), "{file}");
            for y in 0..9 {
                for x in 0..13 {
                    let c = p.px[y * 13 + x];
                    let c = if c >> 24 == 0 { 0 } else { c };
                    assert_eq!(c, want(x, y), "{file} at {x}, {y}: {c:08x} instead of {:08x}", want(x, y));
                }
            }
        }
    }

    #[test]
    fn reads_its_own_pictures() {
        for key in ["pumpkin", "revolver", "crate"] {
            let s = crate::game::catalog::picture(crate::game::catalog::find(key).unwrap());
            let p = decode(&cutout(s)).unwrap();
            assert_eq!((p.w as i32, p.h as i32), (s.w, s.h));
            assert!(p.px.iter().zip(&s.col).all(|(&a, &b)| if b == 0 { a == 0 } else { a == b & 0xff_ffff | 0xff00_0000 }), "{key}");
        }
    }

    #[test]
    fn damaged_pictures_are_only_an_error() {
        assert!(decode(b"BM something else").is_err());
        let mut g = Rng::new(4);
        for (_, f) in [file!("rgba.png"), file!("rgba_laced.png"), file!("palette4.png"), file!("grey16.png")] {
            for _ in 0..3000 {
                let mut v = f.to_vec();
                for _ in 0..1 + g.below(5) {
                    // The size is worth a try more often than the rest.
                    let i = if g.chance(0.3) { 16 + g.below(13) } else { g.below(v.len()) };
                    v[i] = if g.chance(0.3) { g.below(9) as u8 } else { g.u32() as u8 };
                }
                if g.chance(0.2) {
                    v.truncate(g.below(v.len()));
                }
                let _ = decode(&v);
            }
        }
    }

    /// `squashbox --icon assets/icon.ico` makes it anew after a change to the logo.
    #[test]
    fn the_icon_file_is_up_to_date() {
        assert!(crate::app::logo::icon_file("icon.ico") == include_bytes!("../../assets/icon.ico"));
    }

    #[test]
    fn the_mac_icon_adds_up() {
        let f = crate::app::logo::icon_file("icon.icns");
        let num = |i: usize| u32::from_be_bytes(f[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!((&f[..4], num(4)), (&b"icns"[..], f.len()));
        let (mut at, mut sizes) = (8, Vec::new());
        while at < f.len() {
            let end = at + num(at + 4);
            // Every part is one whole PNG file, as wide as it is high.
            assert_eq!((&f[at + 8..at + 12], &f[end - 8..end - 4]), (&b"\x89PNG"[..], &b"IEND"[..]));
            assert_eq!(num(at + 24), num(at + 28));
            sizes.push(num(at + 24));
            at = end;
        }
        assert_eq!((at, sizes), (f.len(), vec![32, 64, 128, 256, 256, 512, 512, 1024]));
    }
}
