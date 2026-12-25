//! What new things start out as, so that nobody has to begin with an empty page.

/// A box with a face. It works at once, and it is easy to paint over.
const BOX: [&str; 16] = [
    "TTTTTTTTTTTTTTTT",
    "TttttttttttttttT",
    "TttttttttttttttT",
    "TttttttttttttttT",
    "TttkktttttkktttT",
    "TttkktttttkktttT",
    "TttttttttttttttT",
    "TttttttttttttttT",
    "TttttttttttttttT",
    "TttktttttttktttT",
    "TtttktttttktttnT",
    "TttttkkkkktttttT",
    "TttttttttttttttT",
    "TttttttttttttnnT",
    "TnnnnnnnnnnnnnnT",
    "TTTTTTTTTTTTTTTT",
];

fn lines(all: &[&str]) -> Vec<String> {
    all.iter().map(|s| s.to_string()).collect()
}

/// The text of a new mod.
pub fn starter(name: &str) -> String {
    let name = name.replace(['"', '\n', '\r'], " ");
    let mut t = format!("name = {}\nversion = 1\n\n[item hello_box]\nabout = Your first thing. Use it and see what happens.\n", name.trim());
    t += "made of = wood\n";
    BOX.iter().for_each(|r| t += &format!("|{r}|\n"));
    t + "when used:\n    say \"Hello! I am new here.\"\n    push up 200\n    sound Pop\n"
}

pub fn thing(name: &str) -> Vec<String> {
    let mut v = vec![format!("name = {name}"), "made of = wood".to_string()];
    // Room to paint on all sides of a little something.
    v.extend((0..24).map(|y| {
        let row: String = (0..24).map(|x| if (8..16).contains(&x) && (8..16).contains(&y) { if x == 8 || y == 8 || x == 15 || y == 15 { 'T' } else { 't' } } else { '.' }).collect();
        format!("|{row}|")
    }));
    v.extend(lines(&["when used:", "    say \"Hello!\""]));
    v
}

/// A drawn map with these rows of letters.
fn map(name: &str, head: &[&str], w: i32, h: i32, f: impl Fn(i32, i32) -> char) -> Vec<String> {
    let mut v = vec![format!("name = {name}")];
    v.extend(lines(head));
    v.extend((0..h).map(|y| format!("|{}|", (0..w).map(|x| f(x, y)).collect::<String>())));
    v
}

pub fn room(name: &str) -> Vec<String> {
    let (w, h) = (52, 17);
    let head = [
        "about = A room of your own.",
        "sky = shed",
        "walls = brick",
        "sound = Room",
        "room = 0 32 1664 480 planks",
        "tile l = lamp 260 yellow",
        "tile h = decor hanging lamp",
        "tile w = decor window",
        "tile x = thing crate",
    ];
    map(name, &head, w, h, |x, y| match (x, y) {
        (_, 0) | (_, 15..) => 'b',
        (8 | 25 | 42, 3) => 'l',
        (8 | 25 | 42, 2) => 'h',
        (15 | 34, 9) => 'w',
        (30..=38, 11) => '=',
        (26, 14) => '@',
        (45 | 46, 14) => 'x',
        _ => '.',
    })
}

pub fn land(name: &str) -> Vec<String> {
    let (w, h) = (110, 34);
    let head = [
        "about = Open land, and all of it yours.",
        "sky = farmland",
        "smooth = yes",
        "sound = Birds",
        "tile f = decor tree",
        "tile g = decor bush",
        "tile d = decor flowers",
    ];
    let hill = |x: i32| {
        let t = x as f32;
        24 - ((t * 0.09).sin() * 2.4 + (t * 0.031 + 1.0).sin() * 3.0) as i32
    };
    map(name, &head, w, h, move |x, y| {
        let g = hill(x);
        // A pond in the lowest spot.
        let pond = (78..92).contains(&x);
        match y {
            _ if pond && y >= 28 && (79..91).contains(&x) && y < 31 => '~',
            _ if pond && y > 27 => '%',
            _ if pond => '.',
            _ if y >= g + 7 => '#',
            _ if y >= g => '%',
            _ if y == g - 1 && x == 55 => '@',
            _ if y == g - 1 && x % 23 == 9 => 'f',
            _ if y == g - 1 && x % 17 == 4 => 'g',
            _ if y == g - 1 && x % 13 == 7 => 'd',
            _ => '.',
        }
    })
}

pub fn cave(name: &str) -> Vec<String> {
    let (w, h) = (96, 36);
    let head = [
        "about = Mind your head.",
        "sky = cavern",
        "light = 45% light blue",
        "smooth = yes",
        "sound = Cave",
        "echo = 80%",
        "tile l = lamp 220 orange",
        "tile b = decor brazier",
        "tile m = decor glowing mushroom",
        "tile t = decor stalactite",
        "tile c = decor crystals",
    ];
    let floor = |x: i32| 26 + ((x as f32 * 0.13).sin() * 1.8 + (x as f32 * 0.05).cos() * 2.0) as i32;
    let roof = |x: i32| 8 + ((x as f32 * 0.17 + 2.0).sin() * 2.2 + (x as f32 * 0.06).sin() * 2.4) as i32;
    map(name, &head, w, h, move |x, y| {
        let (f, r) = (floor(x), roof(x));
        match y {
            _ if y >= f || y <= r => '#',
            _ if y == f - 1 && x == 48 => '@',
            _ if y == f - 1 && x % 24 == 12 => 'b',
            _ if y == f - 3 && x % 24 == 12 => 'l',
            _ if y == f - 1 && x % 11 == 5 => 'm',
            _ if y == f - 1 && x % 29 == 3 => 'c',
            _ if y == r + 4 && x % 13 == 8 => 't',
            _ => '.',
        }
    })
}
