//! "Rindle", the game's own pixel typeface. Seven pixels tall, proportional, two-pixel tails.
//!
//! Each glyph is a width and nine rows. A row is one base-32 digit whose bits are the pixels,
//! leftmost pixel in the highest bit.

use std::sync::OnceLock;

pub const HEIGHT: i32 = 9;
pub const LINE: i32 = 10;

#[rustfmt::skip]
const GLYPHS: &[(char, u8, &str)] = &[
    (' ', 2, "000000000"),
    ('A', 4, "699f99900"), ('B', 4, "e99e99e00"), ('C', 4, "698889600"), ('D', 4, "e99999e00"),
    ('E', 4, "f88e88f00"), ('F', 4, "f88e88800"), ('G', 4, "698b99700"), ('H', 4, "999f99900"),
    ('I', 3, "722222700"), ('J', 4, "311199600"), ('K', 4, "99aca9900"), ('L', 4, "888888f00"),
    ('M', 5, "hrllhhh00"), ('N', 4, "9ddbb9900"), ('O', 4, "699999600"), ('P', 4, "e99e88800"),
    ('Q', 4, "69999a500"), ('R', 4, "e99ea9900"), ('S', 4, "788611e00"), ('T', 5, "v44444400"),
    ('U', 4, "999999600"), ('V', 5, "hhhhaa400"), ('W', 5, "hhhllrh00"), ('X', 4, "996669900"),
    ('Y', 5, "hha444400"), ('Z', 4, "f12488f00"),
    ('a', 4, "006179700"), ('b', 4, "88e999e00"), ('c', 3, "003444300"), ('d', 4, "117999700"),
    ('e', 4, "0069f8700"), ('f', 3, "346444400"), ('g', 4, "007999716"), ('h', 4, "88e999900"),
    ('i', 1, "101111100"), ('j', 2, "101111112"), ('k', 4, "889aca900"), ('l', 2, "222222100"),
    ('m', 5, "00qllll00"), ('n', 4, "00e999900"), ('o', 4, "006999600"), ('p', 4, "00e999e88"),
    ('q', 4, "007999711"), ('r', 3, "005644400"), ('s', 4, "007861e00"), ('t', 3, "227222100"),
    ('u', 4, "009999700"), ('v', 3, "005555200"), ('w', 5, "00hllla00"), ('x', 3, "005525500"),
    ('y', 4, "009999716"), ('z', 4, "00f168f00"),
    ('0', 4, "69bd99600"), ('1', 3, "262222700"), ('2', 4, "691248f00"), ('3', 4, "e11611e00"),
    ('4', 4, "999f11100"), ('5', 4, "f8e119600"), ('6', 4, "688e99600"), ('7', 4, "f11224400"),
    ('8', 4, "699699600"), ('9', 4, "699711600"),
    ('.', 1, "000000100"), (',', 2, "000001120"), (':', 1, "000100100"), (';', 2, "000100120"),
    ('!', 1, "111110100"), ('?', 4, "691240400"), ('\'', 1, "110000000"), ('"', 3, "550000000"),
    ('-', 3, "000070000"), ('+', 3, "000272000"), ('=', 3, "000707000"), ('/', 3, "112224400"),
    ('\\', 3, "442221100"), ('(', 2, "122222100"), (')', 2, "211111200"), ('[', 2, "322222300"),
    (']', 2, "311111300"), ('<', 3, "012421000"), ('>', 3, "042124000"), ('%', 5, "pq248bj00"),
    ('*', 3, "052500000"), ('#', 5, "0avava000"), ('&', 5, "cik8lid00"), ('@', 5, "ehnlnge00"),
    ('_', 4, "0000000f0"), ('|', 1, "111111110"), ('~', 4, "0005a0000"), ('^', 3, "250000000"),
    ('$', 5, "4fke5u400"), ('`', 2, "210000000"), ('{', 3, "122422100"), ('}', 3, "422122400"),
    ('\u{d7}', 3, "000525000"), ('\u{b0}', 3, "252000000"), ('\u{2022}', 2, "000330000"),
];

#[derive(Clone, Copy, Default)]
pub struct Glyph {
    pub w: i32,
    pub rows: [u8; HEIGHT as usize],
}

fn table() -> &'static [Glyph; 256] {
    static T: OnceLock<[Glyph; 256]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [Glyph::default(); 256];
        for &(ch, w, rows) in GLYPHS {
            if (ch as u32) < 256 {
                let g = &mut t[ch as usize];
                g.w = w as i32;
                for (r, d) in g.rows.iter_mut().zip(rows.chars()) {
                    *r = d.to_digit(32).unwrap_or(0) as u8;
                }
            }
        }
        // Anything unknown shows as a small box rather than vanishing.
        let boxy = Glyph { w: 4, rows: [15, 9, 9, 9, 9, 9, 15, 0, 0] };
        for g in t.iter_mut() {
            if g.w == 0 {
                *g = boxy;
            }
        }
        t
    })
}

#[inline]
pub fn glyph(c: char) -> Glyph {
    let t = table();
    if (c as u32) < 256 {
        t[c as usize]
    } else {
        t['?' as usize]
    }
}

/// Pixel width of a line of text.
pub fn width(s: &str) -> i32 {
    s.chars().map(|c| glyph(c).w + 1).sum::<i32>().max(1) - 1
}

/// Break text into lines no wider than `max` pixels.
pub fn wrap(s: &str, max: i32) -> Vec<String> {
    let mut out = Vec::new();
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let joined = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if width(&joined) > max && !line.is_empty() {
                out.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = joined;
            }
        }
        out.push(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printable_ascii_is_covered() {
        for c in ' '..='~' {
            assert!(GLYPHS.iter().any(|g| g.0 == c), "missing glyph {c:?}");
        }
    }

    #[test]
    fn glyph_rows_fit_their_width() {
        for &(c, w, rows) in GLYPHS {
            assert_eq!(rows.len(), 9, "{c:?}");
            for d in rows.chars() {
                let v = d.to_digit(32).unwrap_or(0);
                assert!(v < 1 << w, "glyph {c:?} is wider than {w}");
            }
        }
    }

    #[test]
    fn wrapping_respects_the_limit() {
        let t = "the quick brown gourd rolls over the lazy scarecrow";
        for l in wrap(t, 60) {
            assert!(width(&l) <= 60, "{l:?}");
        }
        assert_eq!(wrap(t, 60).join(" "), t);
    }
}
