//! Squeezing bytes and letting them out again: deflate, and zip files, which mods travel in.
//!
//! The compressor is ordinary deflate with the fixed code table. Pixel art repeats itself so much
//! that finding the repeats is most of the win, and it keeps this to a page of code. The other
//! direction has to cope with whatever other programs wrote, so it knows every kind of block. It
//! never trusts a file: anything odd ends in `None`, never in a crash.

const LEN: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_BITS: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DIST_BITS: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

/// Collects bits, lowest first.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.acc |= v << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    /// Codes go in highest bit first, unlike everything else.
    fn code(&mut self, v: u32, n: u32) {
        self.put(v.reverse_bits() >> (32 - n), n);
    }
    fn symbol(&mut self, s: u32) {
        match s {
            0..=143 => self.code(0x30 + s, 8),
            144..=255 => self.code(0x190 + s - 144, 9),
            256..=279 => self.code(s - 256, 7),
            _ => self.code(0xc0 + s - 280, 8),
        }
    }
    fn repeat(&mut self, len: usize, dist: usize) {
        let k = LEN.partition_point(|&b| b as usize <= len) - 1;
        self.symbol(257 + k as u32);
        self.put((len - LEN[k] as usize) as u32, LEN_BITS[k] as u32);
        let k = DIST.partition_point(|&b| b as usize <= dist) - 1;
        self.code(k as u32, 5);
        self.put((dist - DIST[k] as usize) as u32, DIST_BITS[k] as u32);
    }
}

pub fn deflate(raw: &[u8]) -> Vec<u8> {
    const WINDOW: usize = 1 << 15;
    const NEVER: u32 = u32::MAX;
    let mut b = Bits::default();
    // One block, the last, with the fixed codes.
    b.put(0b011, 3);
    let mut newest = vec![NEVER; 1 << 15];
    let mut older = vec![NEVER; WINDOW];
    let key = |i: usize| (u32::from_le_bytes([raw[i], raw[i + 1], raw[i + 2], raw[i + 3]]).wrapping_mul(0x9e37_79b1) >> 17) as usize;
    let mut i = 0;
    while i < raw.len() {
        let (mut len, mut dist) = (0, 0);
        if i + 4 <= raw.len() {
            let most = (raw.len() - i).min(258);
            let mut at = newest[key(i)];
            for _ in 0..32 {
                let j = at as usize;
                if at == NEVER || i - j > WINDOW {
                    break;
                }
                let n = raw[i..i + most].iter().zip(&raw[j..]).take_while(|(a, b)| a == b).count();
                if n > len {
                    (len, dist) = (n, i - j);
                    if n == most {
                        break;
                    }
                }
                // Slots get reused, so stop as soon as the trail doesn't lead further back.
                at = older[j % WINDOW];
                if at != NEVER && at as usize >= j {
                    break;
                }
            }
        }
        let step = if len >= 4 {
            b.repeat(len, dist);
            len
        } else {
            b.symbol(raw[i] as u32);
            1
        };
        for k in i..(i + step).min(raw.len().saturating_sub(3)) {
            let h = key(k);
            older[k % WINDOW] = newest[h];
            newest[h] = k as u32;
        }
        i += step;
    }
    b.symbol(256);
    b.put(0, 7);
    b.out
}

/// Hands out bits, lowest first.
struct Tap<'a> {
    d: &'a [u8],
    at: usize,
    acc: u64,
    n: u32,
}

impl Tap<'_> {
    fn bits(&mut self, n: u32) -> Option<usize> {
        while self.n < n {
            self.acc |= (*self.d.get(self.at)? as u64) << self.n;
            self.at += 1;
            self.n += 8;
        }
        let v = self.acc & ((1 << n) - 1);
        self.acc >>= n;
        self.n -= n;
        Some(v as usize)
    }
}

/// A table of codes, short ones first.
struct Codes {
    /// How many there are of each length.
    count: [i32; 16],
    symbol: Vec<u16>,
}

impl Codes {
    /// From the length of every symbol's code.
    fn new(lens: &[u8]) -> Option<Codes> {
        let mut count = [0; 16];
        for &l in lens {
            *count.get_mut(l as usize)? += 1;
        }
        count[0] = 0;
        let mut left = 1;
        for c in &count[1..] {
            left = left * 2 - c;
            if left < 0 {
                return None;
            }
        }
        let mut at = [0; 16];
        for l in 1..15 {
            at[l + 1] = at[l] + count[l] as usize;
        }
        let mut symbol = vec![0; lens.len()];
        for (s, &l) in lens.iter().enumerate().filter(|l| *l.1 != 0) {
            symbol[at[l as usize]] = s as u16;
            at[l as usize] += 1;
        }
        Some(Codes { count, symbol })
    }

    fn read(&self, t: &mut Tap) -> Option<usize> {
        let (mut code, mut first, mut at) = (0, 0, 0);
        for n in &self.count[1..] {
            code |= t.bits(1)? as i32;
            if code - n < first {
                return self.symbol.get((at + code - first) as usize).map(|&s| s as usize);
            }
            at += n;
            first = (first + n) * 2;
            code *= 2;
        }
        None
    }
}

/// Undo [`deflate`], whoever did it. `None` if the data is damaged or more than `most` bytes come out.
pub fn inflate(z: &[u8], most: usize) -> Option<Vec<u8>> {
    let mut t = Tap { d: z, at: 0, acc: 0, n: 0 };
    let mut out = Vec::new();
    loop {
        let last = t.bits(1)? == 1;
        let (lens, dists) = match t.bits(2)? {
            0 => {
                // Plain bytes, starting at the next whole one.
                t.at -= (t.n / 8) as usize;
                (t.acc, t.n) = (0, 0);
                let head = t.d.get(t.at..t.at + 4)?;
                let n = u16::from_le_bytes([head[0], head[1]]);
                if n != !u16::from_le_bytes([head[2], head[3]]) || out.len() + n as usize > most {
                    return None;
                }
                out.extend(t.d.get(t.at + 4..t.at + 4 + n as usize)?);
                t.at += 4 + n as usize;
                if last {
                    return Some(out);
                }
                continue;
            }
            1 => {
                let len: Vec<u8> = (0..288).map(|s| if s < 144 { 8 } else if s < 256 { 9 } else if s < 280 { 7 } else { 8 }).collect();
                (Codes::new(&len)?, Codes::new(&[5; 30])?)
            }
            2 => {
                let (nl, nd, nc) = (t.bits(5)? + 257, t.bits(5)? + 1, t.bits(4)? + 4);
                let mut len = [0u8; 19];
                for i in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].into_iter().take(nc) {
                    len[i] = t.bits(3)? as u8;
                }
                let short = Codes::new(&len)?;
                let mut all: Vec<u8> = Vec::with_capacity(nl + nd);
                while all.len() < nl + nd {
                    let (v, n) = match short.read(&mut t)? {
                        16 => (*all.last()?, 3 + t.bits(2)?),
                        17 => (0, 3 + t.bits(3)?),
                        18 => (0, 11 + t.bits(7)?),
                        s => (s as u8, 1),
                    };
                    all.extend(std::iter::repeat_n(v, n));
                }
                if all.len() != nl + nd {
                    return None;
                }
                (Codes::new(&all[..nl])?, Codes::new(&all[nl..])?)
            }
            _ => return None,
        };
        loop {
            match lens.read(&mut t)? {
                256 => break,
                s if s < 256 => out.push(s as u8),
                s => {
                    let len = *LEN.get(s - 257)? as usize + t.bits(LEN_BITS[s - 257] as u32)?;
                    let k = dists.read(&mut t)?;
                    let dist = *DIST.get(k)? as usize + t.bits(DIST_BITS[k] as u32)?;
                    if dist > out.len() || out.len() + len > most {
                        return None;
                    }
                    for i in out.len() - dist..out.len() - dist + len {
                        out.push(out[i]);
                    }
                }
            }
            if out.len() > most {
                return None;
            }
        }
        if last {
            return Some(out);
        }
    }
}

/// The checksum of PNG and zip files. Start with `!0` and turn the result around at the end.
pub fn crc(data: &[u8], mut c: u32) -> u32 {
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    c
}

/// Files by name.
pub type Files = Vec<(String, Vec<u8>)>;

/// Pack files into one.
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let small = deflate(data);
        let (how, body) = if small.len() < data.len() { (8u16, &small) } else { (0, data) };
        // Version, flags (names are UTF-8), method, time and date: nobody needs to know when.
        let mut head = Vec::new();
        for x in [20, 1 << 11, how, 0, 0x21] {
            head.extend(x.to_le_bytes());
        }
        for x in [!crc(data, !0), body.len() as u32, data.len() as u32] {
            head.extend(x.to_le_bytes());
        }
        head.extend((name.len() as u16).to_le_bytes());
        head.extend([0, 0]);
        list.extend(b"PK\x01\x02\x14\x00");
        list.extend(&head);
        list.extend([0; 10]);
        list.extend((out.len() as u32).to_le_bytes());
        list.extend(name.as_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(&head);
        out.extend(name.as_bytes());
        out.extend(body);
    }
    let at = out.len() as u32;
    let n = (files.len() as u16).to_le_bytes();
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([n, n].concat());
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0, 0]);
    out
}

/// Unpack the files whose names pass `want`. Damaged ones are left out, and so is everything beyond
/// `most` bytes. `None` if it is no zip file at all.
pub fn unzip(z: &[u8], want: impl Fn(&str) -> bool, most: usize) -> Option<Files> {
    let u16_at = |i: usize| Some(u16::from_le_bytes(z.get(i..i + 2)?.try_into().ok()?) as usize);
    let u32_at = |i: usize| Some(u32::from_le_bytes(z.get(i..i + 4)?.try_into().ok()?) as usize);
    // The list of files is at the end, in front of a comment nobody ever writes.
    let from = z.len().checked_sub(22)?;
    let end = (from.saturating_sub(65_536)..=from).rev().find(|&i| z[i..].starts_with(b"PK\x05\x06"))?;
    let (n, mut at) = (u16_at(end + 10)?, u32_at(end + 16)?);
    let mut left = most;
    let mut out = Vec::new();
    for _ in 0..n {
        if !z.get(at..)?.starts_with(b"PK\x01\x02") {
            break;
        }
        let (how, sum, small, full, long, start) = (u16_at(at + 10)?, u32_at(at + 16)?, u32_at(at + 20)?, u32_at(at + 24)?, u16_at(at + 28)?, u32_at(at + 42)?);
        let name = String::from_utf8_lossy(z.get(at + 46..at + 46 + long)?).replace('\\', "/");
        at += 46 + long + u16_at(at + 30)? + u16_at(at + 32)?;
        if name.ends_with('/') || !want(&name) || full > left {
            continue;
        }
        let one = || {
            if !z.get(start..)?.starts_with(b"PK\x03\x04") {
                return None;
            }
            let from = start + 30 + u16_at(start + 26)? + u16_at(start + 28)?;
            let body = z.get(from..from.checked_add(small)?)?;
            let data = match how {
                0 => body.to_vec(),
                8 => inflate(body, full)?,
                _ => return None,
            };
            (data.len() == full && !crc(&data, !0) == sum as u32).then_some(data)
        };
        if let Some(data) = one() {
            left -= data.len();
            out.push((name, data));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Rng;

    #[test]
    fn packing_loses_nothing() {
        let mut g = Rng::new(3);
        let noise: Vec<u8> = (0..5000).map(|_| g.u32() as u8).collect();
        let tiles: Vec<u8> = (0..150_000).map(|i| if i / 700 % 3 == 0 { (i % 48) as u8 } else { (g.u32() >> 30) as u8 }).collect();
        let far: Vec<u8> = [&noise[..], &vec![7; 32_768 - 5000], &noise[..], &noise[..9]].concat();
        for raw in [&[][..], &[1], &[1, 1, 1], &[9; 1000], &noise, &tiles, &far] {
            let z = deflate(raw);
            assert!(inflate(&z, raw.len()).as_deref() == Some(raw), "{} bytes came back different", raw.len());
            assert!(raw.is_empty() || inflate(&z, raw.len() - 1).is_none(), "more came out than allowed");
        }
        assert!(deflate(&tiles).len() < tiles.len() / 2);
        assert!(deflate(&[9; 100_000]).len() < 1000);
    }

    /// Streams written by zlib, with tables of their own, and one that isn't packed at all.
    #[test]
    fn reads_what_others_wrote() {
        let raw: Vec<u8> = (0..3000u32).map(|i| b"squash and gourds"[(i * i / 7 % 17) as usize]).collect();
        let theirs = include_bytes!("../assets/test/gourds.deflate");
        assert!(inflate(theirs, 3000).unwrap() == raw);
        let plain = [&[1, 5, 0, 250, 255][..], b"hello"].concat();
        assert_eq!(inflate(&plain, 5).unwrap(), b"hello");
    }

    #[test]
    fn damage_does_no_harm() {
        let mut g = Rng::new(8);
        let theirs = include_bytes!("../assets/test/gourds.deflate");
        let file = zip(&[("a.txt".into(), b"hello hello hello hello".to_vec()), ("b/c.png".into(), theirs.to_vec())]);
        for _ in 0..4000 {
            let mut z = theirs.to_vec();
            let mut f = file.clone();
            for v in [&mut z, &mut f] {
                for _ in 0..1 + g.below(4) {
                    let i = g.below(v.len());
                    v[i] = g.u32() as u8;
                }
                if g.chance(0.3) {
                    v.truncate(g.below(v.len()));
                }
            }
            let _ = inflate(&z, 5000);
            let _ = unzip(&f, |_| true, 10_000);
        }
        for n in 0..600 {
            let junk: Vec<u8> = (0..n % 90).map(|_| g.u32() as u8).collect();
            let _ = (inflate(&junk, 5000), unzip(&junk, |_| true, 5000));
        }
    }

    #[test]
    fn archives_survive_a_round_trip() {
        let files = vec![("mod.txt".to_string(), b"name = One\n".repeat(40)), ("pictures/zażółć.png".to_string(), vec![1, 2, 3]), ("empty".to_string(), vec![])];
        let z = zip(&files);
        assert_eq!(unzip(&z, |_| true, 1000).unwrap(), files);
        assert_eq!(unzip(&z, |n| n.ends_with(".png"), 1000).unwrap(), files[1..2]);
        // Too large for the space there is: left out, the rest still comes.
        assert_eq!(unzip(&z, |_| true, 100).unwrap(), files[1..]);
        assert!(unzip(b"not a zip file, honestly not", |_| true, 1000).is_none());
    }
}
