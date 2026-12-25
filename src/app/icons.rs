//! Small pictures for buttons, drawn as text.

use crate::gfx::pix::Sprite;
use std::sync::OnceLock;

/// Letters to colours. `w` is replaced by whatever tint a plain icon is drawn in.
fn color(c: u8) -> u32 {
    match c {
        b'#' => 0x1a1423,
        b'w' => 0xf4f1e4,
        b's' => 0xffe8c2,
        b'g' => 0x9aa1b3,
        b'd' => 0x6d7489,
        b'o' => 0xf59038,
        b'e' => 0xdd6a22,
        b'y' => 0xffd75e,
        b'r' => 0xd9413f,
        b'b' => 0x6fa8dc,
        b'n' => 0x74a748,
        b'k' => 0x946340,
        b't' => 0xd9ab78,
        _ => 0,
    }
}

macro_rules! icons {
    ($($(#[$note:meta])* $name:ident = [$($row:literal),* $(,)?];)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon { $($(#[$note])* $name),* }
        const ART: &[&[&str]] = &[$(&[$($row),*]),*];
    };
}

icons! {
    Arrow = [
        "##.........",
        "#w#........",
        "#ww#.......",
        "#www#......",
        "#wwww#.....",
        "#wwwww#....",
        "#wwwwww#...",
        "#wwwwwww#..",
        "#wwwwwwww#.",
        "#wwwww####.",
        "#ww#ww#....",
        "#w#.#ww#...",
        "##..#ww#...",
        ".....##....",
    ];
    Fist = [
        "...#######...",
        "..#ss#ss#s##.",
        "..#ss#ss#s#s#",
        ".##ss#ss#s#s#",
        "#ss#ssssssss#",
        "#ssssssssss#.",
        ".#sssssssss#.",
        "..#ssssssss#.",
        "...#ssssss#..",
        "...########..",
    ];
    Hand = [
        "....##.......",
        "...#ss#......",
        "...#ss#......",
        "...#ss###....",
        "...#ss#ss##..",
        ".###ss#ss#s#.",
        "#ss#ssssssss#",
        "#sssssssssss#",
        ".#ssssssssss#",
        "..#sssssssss#",
        "..#ssssssss#.",
        "...#ssssss#..",
        "...########..",
    ];
    Rope = [
        "..#######....",
        ".#ttttttt#...",
        "#tk#####kt#..",
        "#t#.....#t#..",
        "#tk#####kt#..",
        "#ktttttttk#..",
        "#tk#####kt#..",
        "#ktttttttk#..",
        "#tk#####kt#..",
        ".#ttttttt#t#.",
        "..#######.#t#",
        "...........#t",
        "............#",
    ];
    Rod = [
        "..........##.",
        ".........#ww#",
        ".........#gg#",
        "........#g##.",
        ".......#g#...",
        "......#g#....",
        ".....#g#.....",
        "....#g#......",
        "...#g#.......",
        ".##g#........",
        "#ww#.........",
        "#gg#.........",
        ".##..........",
    ];
    Spring = [
        ".###########.",
        ".#ggggggggg#.",
        ".###########.",
        "..#ww#.......",
        "...##ww##....",
        ".....##ww##..",
        ".......##ww#.",
        ".....##ww##..",
        "...##ww##....",
        "..#ww#.......",
        ".###########.",
        ".#ggggggggg#.",
        ".###########.",
    ];
    /// Passes through things.
    Ghost = [
        "..#####..",
        ".#wwwww#.",
        "#www#w#w#",
        "#www#w#w#",
        "#wwwwwww#",
        "#wwwwwww#",
        "#wwwwwww#",
        "#w#ww#ww#",
        ".#.##.##.",
    ];
    /// Weighs nothing.
    Feather = [
        ".......##",
        "....##ww#",
        "...#wwww#",
        "..#wwgw#.",
        ".#wwgww#.",
        ".#wgww#..",
        ".#gww#...",
        "#g###....",
        "##.......",
    ];
    Weld = [
        "......#......",
        ".....#y#.....",
        "..##.#y#.##..",
        "..#y##y##y#..",
        "...#yywyy#...",
        ".###ywwwy###.",
        "#yyywwwwwyyy#",
        ".###ywwwy###.",
        "...#yywyy#...",
        "..#y##y##y#..",
        "..##.#y#.##..",
        ".....#y#.....",
        "......#......",
    ];
    Hinge = [
        "....#####....",
        "..##ggggg##..",
        ".#ggwwwggdd#.",
        ".#gww###gdd#.",
        "#ggw#yyy#gdd#",
        "#gg#yyyyy#dd#",
        "#gg#yy#yy#dd#",
        "#gg#yyyyy#dd#",
        "#gdd#yyy#ddd#",
        ".#ddd###ddd#.",
        ".#ddddddddd#.",
        "..##ddddd##..",
        "....#####....",
    ];
    Wire = [
        "...##...##...",
        "..#gg#.#gg#..",
        "..#gg#.#gg#..",
        ".###########.",
        ".#rrrrrrrrr#.",
        ".#rwrrrrrrr#.",
        ".#rrrrrrrrr#.",
        "..#rrrrrrr#..",
        "...#rrrrr#...",
        "....##r##....",
        ".....#r#.....",
        ".....#r####..",
        "......#rrrr#.",
    ];
    Cut = [
        ".##.......##.",
        ".#w#.....#w#.",
        "..#w#...#w#..",
        "..#gw#.#wg#..",
        "...#gw#wg#...",
        "....#gwg#....",
        ".....#g#.....",
        "....#r#r#....",
        "..###r#r###..",
        ".#rrr#.#rrr#.",
        ".#r#r#.#r#r#.",
        ".#rrr#.#rrr#.",
        "..###...###..",
    ];
    Fire = [
        "......#......",
        ".....#r#.....",
        ".....#rr#....",
        "....#rorr#...",
        "...#rroor#...",
        "..#rrooyrr#..",
        "..#rooyyor#..",
        ".#rooyywyor#.",
        ".#royywwyor#.",
        ".#royywwyor#.",
        "..#rooyyor#..",
        "...#rrrrr#...",
        "....#####....",
    ];
    Drop = [
        "......#......",
        ".....#b#.....",
        ".....#b#.....",
        "....#bbb#....",
        "....#bbb#....",
        "...#bbbbb#...",
        "..#bbbbbbb#..",
        "..#bwbbbbb#..",
        ".#bwbbbbbbb#.",
        ".#bwwbbbbbb#.",
        "..#bwwbbbb#..",
        "...#bbbbb#...",
        "....#####....",
    ];
    Zap = [
        ".......####..",
        "......#yyy#..",
        ".....#yyy#...",
        "....#yyy#....",
        "...#yyy#.....",
        "..#yyyy####..",
        "..#yyyyyyy#..",
        "..####yyy#...",
        ".....#yy#....",
        "....#yy#.....",
        "....#y#......",
        "...#y#.......",
        "...##........",
    ];
    Broom = [
        ".........##..",
        "........#kk#.",
        ".......#kt#..",
        "......#kt#...",
        ".....#kt#....",
        "....#kt#.....",
        "..###t#......",
        ".#rrrr#......",
        "#yyyyyy#.....",
        "#yoyyoyy#....",
        "#yoyyoyy#....",
        ".#yoyoyy#....",
        "..######.....",
    ];
    Stall = [
        "...###############...",
        "..#eeessseeessseee#..",
        ".#eeesssseeesssseee#.",
        "#eeesssseeeesssseeee#",
        "#eeesssseeeesssseeee#",
        "#eee#sss#eee#sss#eee#",
        ".###.###.###.###.###.",
        "..#kt...........kt#..",
        "..#kt..##.nn.##.kt#..",
        "..#kt.#oo#oo#rr#kt#..",
        "..#kttttttttttttkt#..",
        "..#kkkkkkkkkkkkkkk#..",
        "..#################..",
    ];
    /// Slider handle.
    Knob = [
        "...#nn#..",
        ".###n###.",
        "#oeoooeo#",
        "#oeoyoeo#",
        "#oeoooeo#",
        "#eeoooee#",
        ".#eeeee#.",
        "..#####..",
    ];
    Pause = [
        ".ww...ww.",
        ".ww...ww.",
        ".ww...ww.",
        ".ww...ww.",
        ".ww...ww.",
        ".ww...ww.",
        ".ww...ww.",
        ".ww...ww.",
        ".ww...ww.",
    ];
    Go = [
        ".w.......",
        ".www.....",
        ".wwwww...",
        ".wwwwwww.",
        ".wwwwwwww",
        ".wwwwwww.",
        ".wwwww...",
        ".www.....",
        ".w.......",
    ];
    Slow = [
        "wwwwwwwww",
        ".w.....w.",
        ".wwwwwww.",
        "..wwwww..",
        "...www...",
        "..w.w.w..",
        ".w..w..w.",
        ".wwwwwww.",
        "wwwwwwwww",
    ];
    Undo = [
        "...w.....",
        "..ww.....",
        ".wwwwww..",
        "..ww...w.",
        "...w....w",
        "........w",
        ".......w.",
        "..wwwww..",
        ".........",
    ];
    Gear = [
        "...www...",
        ".w.www.w.",
        "..wwwww..",
        "www...www",
        "www...www",
        "www...www",
        "..wwwww..",
        ".w.www.w.",
        "...www...",
    ];
    Close = [
        "ww...ww",
        ".ww.ww.",
        "..www..",
        "...w...",
        "..www..",
        ".ww.ww.",
        "ww...ww",
    ];
    Left = [
        "....w",
        "...ww",
        "..www",
        ".wwww",
        "..www",
        "...ww",
        "....w",
    ];
    Right = [
        "w....",
        "ww...",
        "www..",
        "wwww.",
        "www..",
        "ww...",
        "w....",
    ];
    Trash = [
        "...www...",
        "wwwwwwwww",
        ".........",
        ".wwwwwww.",
        ".w.w.w.w.",
        ".w.w.w.w.",
        ".w.w.w.w.",
        ".wwwwwww.",
        ".........",
    ];
    Power = [
        "....w....",
        ".w..w..w.",
        "w...w...w",
        "w...w...w",
        "w...w...w",
        "w.......w",
        "w.......w",
        ".w.....w.",
        "..wwwww..",
    ];
    Pin = [
        "..wwwww..",
        "..wwwww..",
        "...www...",
        "...www...",
        ".wwwwwww.",
        "....w....",
        "....w....",
        "....w....",
        ".........",
    ];
    Flip = [
        "..w.w.w..",
        ".ww...ww.",
        "www.w.www",
        ".ww...ww.",
        "..w.w.w..",
        ".........",
        "....w....",
        ".........",
        "....w....",
    ];
    Clone = [
        "wwwwww...",
        "w....w...",
        "w.wwwwww.",
        "w.w....w.",
        "w.w....w.",
        "www....w.",
        "..w....w.",
        "..wwwwww.",
        ".........",
    ];
    Give = [
        "...w.w.w.",
        "...w.w.w.",
        "w..wwwww.",
        "ww.wwwww.",
        ".wwwwwww.",
        "..wwwwww.",
        "..wwwwww.",
        "...wwww..",
        ".........",
    ];
    Down = [
        "...www...",
        "...www...",
        "...www...",
        "wwwwwwwww",
        ".wwwwwww.",
        "..wwwww..",
        "...www...",
        "....w....",
        ".........",
    ];
    Keep = [
        ".wwwwwww.",
        "w.......w",
        "wwwwwwwww",
        "w..www..w",
        "w..www..w",
        "w.......w",
        "w.......w",
        "wwwwwwwww",
        ".........",
    ];
    WalkL = [
        "....w....",
        "...ww....",
        "..wwwwwww",
        ".wwwwwwww",
        "..wwwwwww",
        "...ww....",
        "....w....",
        ".........",
        ".........",
    ];
    WalkR = [
        "....w....",
        "....ww...",
        "wwwwwww..",
        "wwwwwwww.",
        "wwwwwww..",
        "....ww...",
        "....w....",
        ".........",
        ".........",
    ];
    Sit = [
        ".w.......",
        ".w.......",
        ".w.......",
        ".w.......",
        ".wwwwww..",
        ".w....w..",
        ".w....w..",
        ".w....w..",
        ".........",
    ];
    Limp = [
        ".........",
        ".wwww....",
        "...w.....",
        "..w......",
        ".wwww.www",
        ".......w.",
        "......www",
        ".........",
        ".........",
    ];
    Heal = [
        "...www...",
        "...www...",
        "...www...",
        "wwwwwwwww",
        "wwwwwwwww",
        "wwwwwwwww",
        "...www...",
        "...www...",
        "...www...",
    ];
    Untie = [
        "w.......w",
        ".w.....w.",
        "..w...w..",
        "...w.w...",
        "....w....",
        ".ww.w.ww.",
        "w..w.w..w",
        "w..w.w..w",
        ".ww...ww.",
    ];
    Flame = [
        "....w....",
        "...ww....",
        "...www...",
        "..wwwww..",
        ".wwwwwww.",
        ".www.www.",
        ".ww...ww.",
        "..w...w..",
        ".........",
    ];
    World = [
        "..wwwww..",
        ".w..w..w.",
        "w..w.w..w",
        "wwwwwwwww",
        "w..w.w..w",
        "wwwwwwwww",
        "w..w.w..w",
        ".w..w..w.",
        "..wwwww..",
    ];
    Lens = [
        "..www....",
        ".w...w...",
        "w.....w..",
        "w.....w..",
        "w.....w..",
        ".w...w...",
        "..wwwww..",
        ".....www.",
        "......www",
    ];
    Star = [
        "....w....",
        "....w....",
        "...www...",
        "wwwwwwwww",
        ".wwwwwww.",
        "..wwwww..",
        "..wwwww..",
        ".ww...ww.",
        ".w.....w.",
    ];
    Pencil = [
        "......ww.",
        ".....wwww",
        "....w.www",
        "...www.w.",
        "..wwwww..",
        ".wwwww...",
        "w.www....",
        "ww.w.....",
        "www......",
    ];
    Eraser = [
        "....wwww.",
        "...w..www",
        "..w..wwww",
        ".wwwwwwww",
        "w...wwww.",
        "w...www..",
        "wwwwww...",
        ".........",
        "wwwwwwwww",
    ];
    Bucket = [
        "...ww....",
        "..w..w...",
        ".w.www...",
        "w.wwwww..",
        ".wwwwwww.",
        "..wwwww.w",
        "...www..w",
        "....w...w",
        "........w",
    ];
    Dropper = [
        "......ww.",
        ".....wwww",
        "...wwwwww",
        "....wwww.",
        "...w.ww..",
        "..w.w.w..",
        ".w.w.....",
        "w.w......",
        "ww.......",
    ];
    Stroke = [
        ".......ww",
        "......ww.",
        ".....ww..",
        "....ww...",
        "...ww....",
        "..ww.....",
        ".ww......",
        "ww.......",
        "w........",
    ];
    Frame = [
        "wwwwwwwww",
        "wwwwwwwww",
        "ww.....ww",
        "ww.....ww",
        "ww.....ww",
        "ww.....ww",
        "ww.....ww",
        "wwwwwwwww",
        "wwwwwwwww",
    ];
    Mirror = [
        "....w....",
        ".w.....w.",
        "ww..w..ww",
        "www...www",
        "www.w.www",
        "www...www",
        "ww..w..ww",
        ".w.....w.",
        "....w....",
    ];
    Plus = [
        "...ww...",
        "...ww...",
        "...ww...",
        "wwwwwwww",
        "wwwwwwww",
        "...ww...",
        "...ww...",
        "...ww...",
    ];
    Dots = [
        "ww.ww.ww",
        "ww.ww.ww",
    ];
    Redo = [
        ".....w...",
        ".....ww..",
        "..wwwwww.",
        ".wwwwwwww",
        "ww...ww..",
        "w....w...",
        "w........",
        "ww.......",
        ".www.....",
    ];
    Folder = [
        ".####......",
        "#tttt#####.",
        "#ttttttttt#",
        "###########",
        "#yyyyyyyyy#",
        "#yyyyyyyyy#",
        "#yyyyyyyyy#",
        "#ttttttttt#",
        ".#########.",
    ];
    Dice = [
        ".wwwwwwwww.",
        "wwwwwwwwwww",
        "ww##www##ww",
        "ww##www##ww",
        "wwwwwwwwwww",
        "wwww###wwww",
        "wwwwwwwwwww",
        "ww##www##ww",
        "ww##www##ww",
        "wwwwwwwwwww",
        ".wwwwwwwww.",
    ];
}

pub fn art(i: Icon) -> &'static Sprite {
    static ALL: OnceLock<Vec<Sprite>> = OnceLock::new();
    &ALL.get_or_init(|| {
        ART.iter()
            .map(|rows| {
                let (w, h) = (rows[0].len(), rows.len());
                let mut s = Sprite::new(w as i32, h as i32);
                for (y, row) in rows.iter().enumerate() {
                    for (x, c) in row.bytes().enumerate() {
                        s.col[y * w + x] = color(c);
                    }
                }
                s
            })
            .collect()
    })[i as usize]
}

#[cfg(test)]
mod tests {
    #[test]
    fn icons_are_rectangular() {
        for rows in super::ART {
            assert!(rows.iter().all(|r| r.len() == rows[0].len()), "crooked: {rows:#?}");
        }
    }
}
