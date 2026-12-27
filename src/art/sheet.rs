//! Contact sheets for checking the artwork by eye.

use super::*;
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::*;
use crate::gfx::png;

/// Lay sprites out in rows with their names underneath.
pub fn contact(path: &str, width: i32, scale: usize, items: &[(String, Sprite)]) -> std::io::Result<()> {
    let mut spots = Vec::new();
    let (mut x, mut y, mut tall) = (6, 6, 0);
    for (name, s) in items {
        let w = s.w.max(font::width(name)) + 8;
        if x + w > width {
            x = 6;
            y += tall + 18;
            tall = 0;
        }
        spots.push((x, y));
        x += w;
        tall = tall.max(s.h);
    }
    let mut c = Canvas::default();
    c.reset(width, y + tall + 18);
    c.rect(rect(0, 0, width, y + tall + 18), solid(0x57506b));
    for ((name, s), (x, y)) in items.iter().zip(spots) {
        c.sprite(s, x, y);
        c.text(x, y + s.h + 2, name, solid(0xcfc8dc));
    }
    png::save(path, c.w as usize, c.h as usize, &c.px, scale)
}

/// One species put together the way the game hangs its joints.
pub fn assembled(sp: &folk::Species, d: &folk::Doll, mood: folk::Mood) -> Sprite {
    use crate::math::*;
    use folk::part::*;
    let mut at = [V2::ZERO; COUNT];
    let feet = 84.0;
    // Work upwards from the ground.
    let leg = |i: usize| d.bottom[i].y - d.top[i].y;
    let hip_y = feet - (d.sprites[FOOT_L].h as f32 - d.top[FOOT_L].y) - leg(SHIN_L) - leg(THIGH_L);
    let mid = 30.0;
    at[HIP] = v2(mid - d.bottom[HIP].x, hip_y - d.bottom[HIP].y);
    for (th, sh, ft, side) in [(THIGH_L, SHIN_L, FOOT_L, 1.0), (THIGH_R, SHIN_R, FOOT_R, -1.0)] {
        let x = mid + side * d.hip_gap;
        at[th] = v2(x, hip_y) - d.top[th];
        at[sh] = v2(x, hip_y + leg(th)) - d.top[sh];
        at[ft] = v2(x, hip_y + leg(th) + leg(sh)) - d.top[ft];
    }
    at[BELLY] = v2(mid, at[HIP].y + d.top[HIP].y) - d.bottom[BELLY];
    at[CHEST] = v2(mid, at[BELLY].y + d.top[BELLY].y) - d.bottom[CHEST];
    at[HEAD] = v2(mid, at[CHEST].y + d.top[CHEST].y) - d.bottom[HEAD];
    for (ar, fo, side) in [(ARM_L, FORE_L, 1.0), (ARM_R, FORE_R, -1.0)] {
        let s = v2(mid + side * d.shoulder, at[CHEST].y + 3.0);
        at[ar] = s - d.top[ar];
        at[fo] = at[ar] + d.bottom[ar] - d.top[fo];
    }
    let mut p = Pix::new(60, 88, Mat::Rind);
    for i in [ARM_L, FORE_L, THIGH_L, SHIN_L, FOOT_L, HIP, BELLY, CHEST, HEAD, THIGH_R, SHIN_R, FOOT_R, ARM_R, FORE_R] {
        p.stamp(&d.sprites[i], at[i].x.round() as i32, at[i].y.round() as i32);
        if i == HEAD {
            let glow = if matches!(mood, folk::Mood::Dead) { 0.0 } else { 1.0 };
            p.stamp(&folk::face(&d.sprites[HEAD], sp.face, mood, glow, 0), at[i].x.round() as i32, at[i].y.round() as i32);
        }
    }
    p.done()
}

/// Every backdrop with a bit of ground, a crate and a couple of folk in front of it.
fn views(dir: &str) -> std::io::Result<()> {
    use crate::gfx::terrain::{Block, Skin, Terrain};
    use crate::gfx::view::*;
    use crate::math::*;
    let maps: [(&str, fn(f32) -> crate::gfx::backdrop::Backdrop, Skin, [f32; 3]); 6] = [
        ("patch", scenery::patch, Skin::Soil, [0.86, 0.78, 0.84]),
        ("cellar", scenery::cellar, Skin::Brick, [0.42, 0.36, 0.46]),
        ("quarry", scenery::quarry, Skin::Rock, [0.95, 0.97, 1.0]),
        ("pond", scenery::pond, Skin::Soil, [0.94, 0.9, 0.95]),
        ("shed", scenery::shed, Skin::Tiles, [1.0, 1.0, 1.0]),
        ("moon", scenery::moonrise, Skin::Moon, [0.66, 0.6, 0.86]),
    ];
    for (name, back, skin, ambient) in maps {
        let ground = 700.0;
        let blocks = [
            Block::rect(0.0, ground, 2048.0, 1024.0, skin),
            Block::poly(&[(700.0, ground), (860.0, ground - 60.0), (980.0, ground - 60.0), (980.0, ground)], skin),
        ];
        let land = Terrain::build(v2(2048.0, 1024.0), &blocks, Default::default(), None);
        let back = back(ground);
        let who = |s: usize, m| assembled(&folk::SPECIES[s], &folk::doll(&folk::SPECIES[s]), m);
        let (pump, melon) = (who(0, folk::Mood::Happy), who(2, folk::Mood::Calm));
        let crate_ = props::draw("crate");
        let lamp = props::draw("lantern");
        let spr = |s, x: f32, foot: f32, n: u32| Op::Spr { s, p: v2(x, ground - foot), org: v2(0.0, 0.0), rot: Rot::ID, id: id::body(n, 0), tint: 0, amount: 0, glow: 0 };
        let ops = [spr(&pump, 560.0, 84.0, 1), spr(&melon, 640.0, 84.0, 2), spr(&crate_, 760.0, 60.0, 3), spr(&lamp, 520.0, 16.0, 4)];
        let mut v = View::default();
        v.resize(640, 360);
        v.render(&Scene {
            cam: v2(400.0, 460.0),
            back: &back,
            blobs: &[],
            land: &land,
            ops: &ops,
            dots: &[],
            lights: &[Light { p: v2(528.0, ground - 7.0), r: 130.0, c: [0.7, 0.5, 0.25] }],
            ambient,
            rooms: &[],
            sky: [1.0; 3],
            time: 0.0,
            hover: 0,
        });
        png::save(&format!("{dir}/map_{name}.png"), 640, 360, &v.out, 2)?;
    }
    // Every kind of ground.
    let mut blocks = Vec::new();
    for (i, &skin) in Skin::ALL.iter().enumerate() {
        let (x, y) = (8.0 + (i % 7) as f32 * 92.0, 20.0 + (i / 7) as f32 * 118.0);
        blocks.push(Block::poly(&[(x, y), (x + 60.0, y), (x + 84.0, y + 16.0), (x + 84.0, y + 92.0), (x, y + 92.0)], skin));
    }
    let land = Terrain::build(v2(704.0, 640.0), &blocks, Default::default(), None);
    let back = scenery::patch(300.0);
    let mut v = View::default();
    v.resize(652, 612);
    v.render(&Scene { cam: V2::ZERO, back: &back, blobs: &[], land: &land, ops: &[], dots: &[], lights: &[], ambient: [1.0; 3], rooms: &[], sky: [1.0; 3], time: 0.0, hover: 0 });
    png::save(&format!("{dir}/map_skins.png"), 652, 612, &v.out, 2)
}

/// Everything places are decorated with.
fn decorations(dir: &str) -> std::io::Result<()> {
    use super::{decor::*, decor2::*};
    use pal::*;
    let warm = 0xffc46a;
    let a: Vec<(&str, Sprite)> = vec![
        ("window dark", window(34, 44, &WOOD, Pane::Dark, 1)),
        ("lit 1", window(34, 44, &WOOD, Pane::Lit(warm), 1)),
        ("lit 2", window(34, 44, &WOOD, Pane::Lit(warm), 2)),
        ("lit 3", window(34, 44, &WHITEWASH, Pane::Lit(0xffe0a0), 3)),
        ("lit 4", window(34, 44, &WHITEWASH, Pane::Lit(warm), 6)),
        ("lit 5", window(34, 44, &WHITEWASH, Pane::Lit(warm), 9)),
        ("sky", window(44, 50, &WHITEWASH, Pane::Sky, 9)),
        ("door", door(34, 74, &GREEN, None, 1)),
        ("door 2", door(34, 74, &CRIMSON, Some(warm), 2)),
        ("shop 0", shop(120, 72, &GREEN, warm, 0, 1)),
        ("shop 1", shop(100, 72, &CRIMSON, warm, 1, 2)),
        ("shop 2", shop(100, 72, &BROWN, warm, 2, 3)),
        ("shop 3", shop(100, 72, &TEAL, warm, 3, 4)),
        ("shop 4", shop(100, 72, &BLUE, warm, 4, 5)),
        ("awning", awning(120, &CRIMSON)),
        ("neon", neon("GOURDS", 0xff5a8a, 2, true)),
        ("off", neon("GOURDS", 0xff5a8a, 2, false)),
        ("neon", neon("OPEN", 0x5ae0ff, 1, true)),
        ("sign", sign("SQUASH & SONS", &WOOD, CREAM, 1)),
        ("lamp", street_lamp(130, true)),
        ("hydrant", hydrant()),
        ("bench", bench(76)),
        ("bin", bin(&GREEN)),
        ("dumpster", dumpster()),
        ("poster 0", poster(0)),
        ("poster 1", poster(1)),
        ("poster 2", poster(2)),
        ("poster 3", poster(3)),
        ("poster 4", poster(4)),
        ("aircon", aircon()),
        ("roof tank", roof_tank()),
        ("antenna", antenna(60)),
        ("parked", parked(&TEAL)),
        ("train", train(320)),
        ("stairs", stairs(120, 110, &WOOD)),
        ("painting 0", painting(44, 34, 0)),
        ("painting 1", painting(34, 44, 1)),
        ("painting 5", painting(34, 44, 5)),
        ("shelf", shelf(70, 1)),
        ("bookcase", bookcase(60, 90, 2)),
        ("cupboards", cupboards(110, &MINT)),
        ("counter", counter(110, &MINT)),
        ("stove", stove()),
        ("bed", bed(100, &BLUE)),
        ("wardrobe", wardrobe()),
        ("clock", clock(true)),
        ("clock", clock(false)),
        ("pendulum", pendulum()),
        ("hanging", hanging_lamp(20, &GREEN)),
        ("fireplace", fireplace()),
        ("radiator", radiator()),
        ("sink", sink()),
        ("toilet", toilet()),
        ("pot plant", pot_plant(1)),
        ("television", television()),
        ("cobweb", cobweb(40)),
        ("vessel", vessel(80, 140, &RUST)),
        ("console", console(110, 44, 1)),
        ("fan", fan_blades(60)),
        ("gear", gear(60, 12, &BRASS)),
        ("truss", truss(120, 18, &CRIMSON)),
        ("furnace", furnace(100, 90)),
        ("ladle", ladle(30)),
        ("warning", warning(0)),
        ("warning", warning(1)),
        ("warning", warning(2)),
        ("warning", warning(3)),
        ("locker", locker(&TEAL, 1)),
        ("specimen 0", specimen(130, 0x62e08a, 0)),
        ("specimen 1", specimen(130, 0xffa04a, 1)),
        ("specimen 2", specimen(130, 0x6ac8ff, 2)),
        ("screen", screen(60, 40, 0, 0x7af08a, 1)),
        ("screen", screen(60, 40, 1, 0x7af08a, 2)),
        ("screen", screen(60, 40, 2, 0x6ac8ff, 3)),
        ("screen", screen(60, 40, 3, 0xffc84a, 4)),
        ("screen", screen(60, 40, 4, 0x7af08a, 5)),
        ("rack", rack(100, 1)),
        ("lab table", lab_table(150, 1)),
        ("whiteboard", whiteboard(100, 56, 1)),
        ("robot arm", robot_arm()),
    ];
    let b: Vec<(&str, Sprite)> = vec![
        ("tree", tree(200, 220, &GREEN, 1)),
        ("autumn", tree(180, 200, &AUTUMN, 2)),
        ("blossom", tree(140, 150, &BLOSSOM, 3)),
        ("dead", dead_tree(140, 150, 4)),
        ("pine", pine(150, false, 1)),
        ("snowy", pine(130, true, 2)),
        ("bush", bush(70, 40, &GREEN, 1)),
        ("tufts", tufts(60, 24, &GREEN, &[0xf07c8c, 0xf4f1e4, 0x7299da], 1)),
        ("reeds", reeds(50, 56, 1)),
        ("fern", fern(60, &GREEN, 1)),
        ("cactus", cactus(90, 2)),
        ("cactus", cactus(60, 3)),
        ("vine", vine(90, &GREEN, 1)),
        ("mushroom", mushroom(36, &CRIMSON, 0)),
        ("glowing", mushroom(50, &TEAL, 150)),
        ("rock", rock(90, 50, &STONE, 1)),
        ("rock", rock(60, 60, &REDROCK, 2)),
        ("crystals", crystals(90, 90, &AQUA, 1, false)),
        ("crystals", crystals(60, 50, &VIOLET, 2, false)),
        ("down", crystals(70, 60, &MAGENTA, 3, true)),
        ("spike", spike(36, 90, &DARKROCK, 1, false)),
        ("spike", spike(30, 70, &DARKROCK, 2, true)),
        ("icicles", icicles(70, 26, 1)),
        ("husk", husk()),
        ("fence", fence(128, &WOOD)),
        ("pickets", pickets(90)),
        ("scarecrow", scarecrow()),
        ("well", well()),
        ("silo", silo(80, 200)),
        ("tools", tool_wall(110, 0)),
        ("preserves", preserves(90, 70, 1)),
        ("sacks", sacks()),
        ("hay stack", hay_stack()),
        ("vane", vane()),
        ("buoy", buoy(&CRIMSON)),
        ("lifebuoy", lifebuoy()),
        ("anchor", anchor()),
        ("net", net(110, 60)),
        ("gull", gull(true)),
        ("gull", gull(false)),
        ("lighthouse", lighthouse(300)),
        ("crane", crane(300, 260, &BRASS)),
        ("hook", hook(40)),
        ("bridge", bridge(240, 190, &CRIMSON)),
        ("mine", mine(90, 84)),
        ("rails", rails(100)),
        ("guidepost", guidepost(&["MINE", "RIVER", "WAY OUT"])),
        ("snowman", snowman()),
        ("skis", skis()),
        ("big wheel", big_wheel(240)),
        ("cabin", cabin(&TEAL)),
        ("tent", tent(200, 150, &CRIMSON)),
        ("stall", stall(120, &BLUE, 0)),
        ("balloons", balloons(1)),
        ("carousel", carousel(200, 150)),
    ];
    use super::{decor4::*, decor5::*};
    let c: Vec<(&str, Sprite)> = vec![
        ("stone 0", tombstone(0, 0)),
        ("stone 1", tombstone(1, 1)),
        ("stone 2", tombstone(2, 2)),
        ("stone 3", tombstone(3, 0)),
        ("crypt", crypt(170, 150)),
        ("iron fence", iron_fence(120)),
        ("gate", gate(190, "HOLLOW HILL")),
        ("coffin", coffin(false)),
        ("open", coffin(true)),
        ("organ", organ(190, 180)),
        ("chandelier", chandelier(150, 40)),
        ("candles", candles()),
        ("armour", armour()),
        ("bat", bat(true)),
        ("bat", bat(false)),
        ("ghost", ghost(1)),
        ("portrait", portrait(0)),
        ("portrait", portrait(1)),
        ("portrait", portrait(2)),
        ("portrait", portrait(3)),
        ("cauldron", cauldron(0x7ae05a)),
        ("stained", stained(60, 130, 1)),
        ("stained", stained(90, 150, 2)),
        ("archway", archway(90, 120, &ASHLAR, 0x241c28)),
        ("banner", banner(90, &CRIMSON, 0)),
        ("banner", banner(90, &BLUE, 1)),
        ("banner", banner(90, &GREEN, 2)),
        ("throne", throne()),
        ("trebuchet", trebuchet()),
        ("portcullis", portcullis(90, 100)),
        ("arms", arms(120, 0)),
        ("shield", shield(&CRIMSON)),
        ("cell", cell(150, 110)),
        ("gibbet", gibbet(30)),
        ("pillory", pillory()),
        ("torch", wall_torch()),
        ("campfire", campfire()),
        ("feast", feast(220)),
        ("palm", palm(180, 1)),
        ("palm", palm(150, 4)),
        ("thicket", thicket(160, 100, 1)),
        ("stone head", stone_head(130)),
        ("totem", totem(3)),
        ("idol", idol()),
        ("spikes", spikes(110, 34)),
        ("parrot", parrot(true)),
        ("parrot", parrot(false)),
        ("leaf hut", leaf_hut(170, 130)),
        ("vent", vent(60, 50, 1)),
        ("drill", drill(230)),
        ("helicopter", helicopter(&CRIMSON)),
        ("seismograph", seismograph()),
    ];
    let d: Vec<(&str, Sprite)> = vec![
        ("porthole", porthole(60)),
        ("panorama", panorama(280, 90)),
        ("solar wing", solar_wing(160, 60)),
        ("space suit", space_suit(&ORANGE)),
        ("sleep pod", sleep_pod(1)),
        ("hydroponics", hydroponics(120, 1)),
        ("rocket", rocket(230, &CRIMSON)),
        ("satellite", satellite()),
        ("ring", station_ring(260)),
        ("airlock", airlock(&CRIMSON)),
        ("nozzle", nozzle(70, 60, true)),
        ("asteroid", asteroid(80, 1)),
        ("asteroid", asteroid(44, 3)),
        ("coral", coral(90, 90, &CORAL, 1)),
        ("coral", coral(80, 70, &VIOLET, 2)),
        ("coral", coral(100, 100, &STRAW, 5)),
        ("brain", brain_coral(80, 44, &MAGENTA, 1)),
        ("fan", sea_fan(110, 90, &PLUM, 1)),
        ("fan", sea_fan(90, 100, &ORANGE, 4)),
        ("kelp", kelp(180, 1)),
        ("anemone", anemone(64, 40, &MAGENTA, 1)),
        ("jelly", jelly(&AQUA, 1)),
        ("jelly", jelly(&MAGENTA, 2)),
        ("shark", shark()),
        ("bones", whale_bones(330)),
        ("submarine", submarine()),
        ("clam", clam(&BLUE)),
        ("amphora", amphora(0)),
        ("amphora", amphora(1)),
        ("starfish", starfish(&ORANGE)),
        ("desk", desk(0)),
        ("desk", desk(1)),
        ("cooler", cooler()),
        ("copier", copier()),
        ("lift", lift_doors(33)),
        ("loo", loo()),
        ("pallet", pallet(1)),
        ("window lift", window_lift(120, 40)),
    ];
    let e: Vec<(&str, Sprite)> = vec![
        ("mug", mug(170, 170, &BLUE, "MUM")),
        ("utensils", utensils(200, 330)),
        ("spice", spice(110, 170, "PEPPER", &IRON)),
        ("spice", spice(110, 170, "CHILI", &CRIMSON)),
        ("kettle", kettle(260, 230, &TEAL)),
        ("soup pot", soup_pot(330, 190, &CRIMSON)),
        ("milk", carton(150, 300, &BLUE, "MILK")),
        ("cereal", cereal(210, 320)),
        ("loaf", loaf(230, 190)),
        ("toaster", toaster(260, 170, &TEAL)),
        ("egg", egg(76, 96, &TAN, true)),
        ("butter", butter(180, 76)),
        ("knife", knife(420, 60)),
        ("clock", big_clock(230)),
        ("cookbook", cookbook(170, 230, &CRIMSON, &["PIES", "AND", "SOUPS"])),
        ("mouse hole", mouse_hole(90, 100)),
        ("wine", wine(80, 280)),
        ("pan", pan(130, 260, &IRON)),
    ];
    for (name, all) in [("decor1", a), ("decor2", b), ("decor3", c), ("decor4", d), ("decor5", e)] {
        let list: Vec<(String, Sprite)> = all.into_iter().map(|(n, s)| (n.to_string(), s)).collect();
        contact(&format!("{dir}/{name}.png"), 900, 2, &list)?;
    }
    Ok(())
}

pub fn dump(dir: &str) -> std::io::Result<()> {
    use folk::Mood::*;
    views(dir)?;
    decorations(dir)?;
    let mut v = Vec::new();
    for sp in &folk::SPECIES {
        for m in [Happy, Calm, Hurt, Scared, Asleep, Dead] {
            v.push((format!("{} {m:?}", sp.key), assembled(sp, &folk::doll(sp), m)));
        }
    }
    contact(&format!("{dir}/folk.png"), 470, 3, &v)?;
    let mut keys: Vec<&str> = Vec::new();
    for src in [include_str!("props.rs"), include_str!("props2.rs"), include_str!("props3.rs")] {
        let body = src.split("pub fn draw(").nth(1).unwrap_or("");
        for line in body.lines() {
            let t = line.trim();
            if t.starts_with('"') && t.contains("=>") {
                for k in t.split("=>").next().unwrap_or("").split('|') {
                    keys.push(k.trim().trim_matches('"'));
                }
            }
        }
    }
    let v: Vec<(String, Sprite)> = keys.iter().map(|k| (k.to_string(), props::draw(k))).collect();
    for (i, part) in v.chunks(48).enumerate() {
        contact(&format!("{dir}/props{}.png", i + 1), 640, 2, part)?;
    }
    Ok(())
}