//! Places from mods: drawn tile by tile, or written down as shapes, and furnished either way.

use super::item::{drawing, pair, shades, title_of, Sheet};
use super::rules::{glow, no_sound, sound};
use super::text::*;
use super::{keep, Names};
use crate::art::{decor, decor2, decor3, decor4, decor5, scenery, scenery2, scenery3};
use crate::audio::Sfx;
use crate::game::maps::{Map, Place, Pool, Prop};
use crate::game::places::room;
use crate::game::places4;
use crate::game::show::{Air, AirK, Beat, Lamp, Live, LiveK};
use crate::gfx::backdrop::Backdrop;
use crate::gfx::pix::{mix, pal, Mat, Pix, Sprite};
use crate::gfx::terrain::{Skin, CHUNK};
use crate::math::*;
use crate::zip::Files;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

pub const FIELDS: &[(&str, &str, &str)] = &[
    ("name", "What it is called on its postcard.", "Banana Island"),
    ("about", "A sentence for the postcard.", "Mind the peel."),
    ("size", "How wide and how high it is, in pixels. A pumpkin is 64 tall. Drawn maps know their size by themselves.", "4096 2048"),
    ("start", "Where one is looking at first.", "2000 1500"),
    ("sky", "What one sees in the distance: patch, shed, cellar, quarry, pond, moon, city, works, bunker, cavern, farmland, mesas, summits, sea, fairground, haunted, kingdom, jungle, volcano, orbit, reef, skyline or kitchen.", "sea"),
    ("horizon", "How far from the top the sky meets the land.", "1500"),
    ("gravity", "The moon has 17%.", "100%"),
    ("light", "How bright it is, and in which colour.", "80% light blue"),
    ("sound", "What one hears all the time: Wind, Birds, Cave, Room, City, Sea and so on.", "Birds"),
    ("echo", "How much it echoes.", "30%"),
    ("temperature", "In degrees. Water freezes below -4.", "20"),
    ("clear water", "How far one can see under water. 100% is a pond, 300% is a tropical sea.", "250%"),
    ("weather", "snow, rain, leaves, dust, fireflies or embers, how much of it, and how strong the wind is.", "snow 40% 20"),
    ("walls", "What closes it off at both ends, or none.", "rock"),
    ("ground", "Solid ground: its corners from left to right, and what it is made of. All below is filled.", "0 1500, 900 1450, 2000 1500 soil"),
    ("block", "A box: left, top, width, height, and what it is made of.", "300 1200 200 32 planks"),
    ("shape", "A shape without dents: up to 8 corners, and what it is made of.", "300 900, 500 900, 400 700 rock"),
    ("pool", "Deep liquid: left, top, width, height, and which.", "900 1520 400 200 water"),
    ("lamp", "Light: where, how far, which colour, and steady, flicker, blink, pulse, faulty or night.", "400 1100 250 yellow flicker"),
    ("room", "A painted wall in the back: left, top, width, height, pattern and colour. Then how bright it is in there.", "300 1200 400 200 bricks brown 60%"),
    ("thing", "An item that stands there: which, where its foot is, and left or fixed.", "crate 700 1500"),
    ("decor", "A decoration behind everything: which, and where its foot is. With \"front\" before everything.", "tree 700 1500"),
    ("picture", "A picture from the mod's folder: which file, and where its foot is. With \"front\" before everything.", "statue.png 800 1500"),
    ("steam", "Also smoke, sparks, drips, bubbles, flame and waterfall: where, how large, how far it goes, and a colour.", "900 1500 6 80 white"),
    ("tile", "What a letter of the drawn map stands for: a kind of ground, a liquid, start, thing KEY, decor NAME or lamp 200 yellow flicker.", "brick"),
    ("tile size", "How many pixels a letter of the map is wide.", "32"),
    ("smooth", "Turns the corners of stairs into slopes. yes or no.", "yes"),
    ("furniture", "A file with everything that stands around, made with \"Keep as furniture\" in the Workshop.", "home.sqsh"),
];

/// How a backdrop goes with everything else: name, picture, light, sound and echo.
type Sky = (&'static str, fn(f32) -> Backdrop, [f32; 3], Sfx, f32);

pub const SKIES: &[Sky] = &[
    ("patch", scenery::patch, [0.86, 0.78, 0.84], Sfx::Dusk, 0.05),
    ("shed", scenery::shed, [1.0, 1.0, 1.0], Sfx::Room, 0.35),
    ("cellar", scenery::cellar, [0.5, 0.45, 0.55], Sfx::Cave, 0.8),
    ("quarry", scenery::quarry, [0.95, 0.97, 1.0], Sfx::Wind, 0.3),
    ("pond", scenery::pond, [0.94, 0.98, 0.95], Sfx::Birds, 0.05),
    ("moon", scenery::moonrise, [0.7, 0.66, 0.82], Sfx::Space, 0.1),
    ("city", scenery2::city, [0.56, 0.56, 0.78], Sfx::City, 0.2),
    ("works", scenery2::works, [0.6, 0.5, 0.5], Sfx::Furnace, 0.5),
    ("bunker", scenery2::bunker, [0.7, 0.75, 0.8], Sfx::Room, 0.4),
    ("cavern", scenery2::cavern, [0.45, 0.45, 0.62], Sfx::Cave, 0.8),
    ("farmland", scenery2::farmland, [1.0, 0.95, 0.88], Sfx::Birds, 0.05),
    ("mesas", scenery2::mesas, [1.0, 0.92, 0.84], Sfx::Wind, 0.1),
    ("summits", scenery2::summits, [0.9, 0.95, 1.0], Sfx::Wind, 0.15),
    ("sea", scenery2::sea, [0.92, 0.96, 1.0], Sfx::Sea, 0.05),
    ("fairground", scenery2::fairground, [0.7, 0.62, 0.8], Sfx::City, 0.05),
    ("haunted", scenery3::haunted, [0.56, 0.6, 0.82], Sfx::Dusk, 0.22),
    ("kingdom", scenery3::kingdom, [1.0, 0.98, 0.95], Sfx::Birds, 0.1),
    ("jungle", scenery3::jungle, [0.94, 1.0, 0.88], Sfx::Birds, 0.14),
    ("volcano", scenery3::volcano, [0.8, 0.6, 0.56], Sfx::Furnace, 0.18),
    ("orbit", scenery3::orbit, [0.78, 0.8, 0.94], Sfx::Space, 0.3),
    ("reef", scenery3::reef, [1.0, 1.0, 1.0], Sfx::Under, 0.35),
    ("skyline", scenery3::skyline, [1.0, 0.97, 0.93], Sfx::Wind, 0.12),
    ("kitchen", scenery3::kitchen, [1.0, 0.95, 0.87], Sfx::Room, 0.24),
];

/// What one may call them as well.
const OTHER_SKIES: [(&str, &str); 22] = [
    ("night evening dusk autumn pumpkins", "patch"),
    ("grid room indoors", "shed"),
    ("dungeon underground", "cellar"),
    ("forest woods pines lake hills", "pond"),
    ("space stars", "moon"),
    ("town street streets downtown", "city"),
    ("factory foundry", "works"),
    ("lab laboratory", "bunker"),
    ("cave", "cavern"),
    ("day sunny field fields farm meadow", "farmland"),
    ("desert canyon", "mesas"),
    ("snow winter mountains ice frost", "summits"),
    ("ocean harbour harbor beach water", "sea"),
    ("fair carnival circus", "fairground"),
    ("graveyard cemetery manor spooky halloween", "haunted"),
    ("castle knights medieval kingdoms", "kingdom"),
    ("temple rainforest tropics", "jungle"),
    ("lava eruption hell", "volcano"),
    ("earth station planet", "orbit"),
    ("underwater seafloor coral", "reef"),
    ("skyscraper skyscrapers tower rooftops", "skyline"),
    ("wallpaper home house", "kitchen"),
];

type Art = fn(i32) -> Sprite;

/// Decorations by name. The number makes every one a little different.
pub const DECOR: &[(&str, Art)] = &[
    ("tree", |n| decor2::tree(140 + n % 40, 160 + n % 50, &pal::GREEN, n as u64)),
    ("autumn tree", |n| decor2::tree(150 + n % 40, 165 + n % 40, &decor2::AUTUMN, n as u64)),
    ("blossom tree", |n| decor2::tree(140 + n % 30, 150 + n % 30, &decor2::BLOSSOM, n as u64)),
    ("dead tree", |n| decor2::dead_tree(120, 140, n as u64)),
    ("pine", |n| decor2::pine(90 + n % 70, false, n)),
    ("snowy pine", |n| decor2::pine(90 + n % 70, true, n)),
    ("bush", |n| decor2::bush(64, 34, &pal::GREEN, n)),
    ("autumn bush", |n| decor2::bush(64, 34, &decor2::AUTUMN, n)),
    ("grass", |n| decor2::tufts(60, 16, &pal::GREEN, &[], n)),
    ("flowers", |n| decor2::tufts(60, 22, &pal::GREEN, &[0xf4f0e0, 0xf0c040, 0xe07070], n)),
    ("reeds", |n| decor2::reeds(44, 60 + n % 20, n)),
    ("fern", |n| decor2::fern(48, &pal::GREEN, n)),
    ("cactus", |n| decor2::cactus(50 + n % 40, n)),
    ("vine", |n| decor2::vine(80 + n % 50, &pal::GREEN, n)),
    ("mushroom", |n| decor2::mushroom(26 + n % 14, &pal::CRIMSON, 0)),
    ("glowing mushroom", |n| decor2::mushroom(26 + n % 14, &pal::TEAL, 200)),
    ("rock", |n| decor2::rock(60 + n % 40, 34, &pal::STONE, n)),
    ("crystals", |n| decor2::crystals(56, 52, &decor2::AQUA, n, false)),
    ("purple crystals", |n| decor2::crystals(56, 52, &decor2::VIOLET, n, false)),
    ("stalagmite", |n| decor2::spike(40, 100, &pal::STONE, n, false)),
    ("stalactite", |n| decor2::spike(40, 100, &pal::STONE, n, true)),
    ("icicles", |n| decor2::icicles(52, 24, n)),
    ("fence", |_| decor2::fence(160, &pal::WOOD)),
    ("pickets", |_| decor2::pickets(160)),
    ("scarecrow", |_| decor2::scarecrow()),
    ("well", |_| decor2::well()),
    ("silo", |_| decor2::silo(110, 300)),
    ("sacks", |_| decor2::sacks()),
    ("haystack", |_| decor2::hay_stack()),
    ("weather vane", |_| decor2::vane()),
    ("buoy", |_| decor2::buoy(&pal::CRIMSON)),
    ("lifebuoy", |_| decor2::lifebuoy()),
    ("anchor", |_| decor2::anchor()),
    ("net", |_| decor2::net(90, 60)),
    ("gull", |n| decor2::gull(n % 2 == 0)),
    ("lighthouse", |_| decor2::lighthouse(420)),
    ("bridge", |_| decor2::bridge(440, 230, &pal::CRIMSON)),
    ("mine", |_| decor2::mine(120, 128)),
    ("snowman", |_| decor2::snowman()),
    ("skis", |_| decor2::skis()),
    ("big wheel", |_| decor2::big_wheel(420)),
    ("tent", |n| decor2::tent(180, 130, [&pal::TEAL, &pal::CRIMSON, &pal::BLUE][n as usize % 3])),
    ("market stall", |n| decor2::stall(130, [&pal::ORANGE, &pal::CRIMSON, &pal::BLUE][n as usize % 3], n)),
    ("balloons", decor2::balloons),
    ("carousel", |_| decor2::carousel(230, 172)),
    ("tool wall", |n| decor2::tool_wall(110, n)),
    ("preserves", |n| decor2::preserves(110, 90, n)),
    ("jack", |n| decor3::jack(30, n % 7)),
    ("curtain", |_| decor3::curtain(180, 118, &pal::CRIMSON)),
    ("bunting", |_| decor3::bunting(196)),
    ("tyre swing", |_| decor3::tyre_swing(90)),
    ("target", |_| decor3::target(56)),
    ("camera", |_| decor3::camera()),
    ("barrel rack", |_| decor3::barrel_rack(3, 2)),
    ("digger", |_| decor3::digger(&pal::STRAW)),
    ("hut", |n| decor3::hut(180, [&pal::TEAL, &pal::CRIMSON, &pal::BROWN][n as usize % 3], n)),
    ("heap", |n| decor3::heap(200, 70, &pal::STONE, n)),
    ("floodlight", |_| decor3::floodlight(180)),
    ("lilies", |n| decor3::lilies(130, n)),
    ("chest", |_| decor3::chest()),
    ("lander", |_| decor3::lander()),
    ("dome", |_| decor3::dome(300, 170)),
    ("solar panel", |_| decor3::solar(90)),
    ("dish", |_| decor3::dish(90)),
    ("flag", |_| decor3::moon_flag(&pal::BLUE)),
    ("wreck", |_| decor3::wreck(&pal::CRIMSON)),
    ("saucer", |_| decor3::saucer()),
    ("window", |n| decor::window(34, 44, &pal::WOOD, decor::Pane::Sky, n)),
    ("lit window", |n| decor::window(34, 44, &pal::STONE, decor::Pane::Lit(0xffd884), n)),
    ("dark window", |n| decor::window(34, 44, &pal::STONE, decor::Pane::Dark, n)),
    ("door", |n| decor::door(34, 74, [&pal::GREEN, &pal::CRIMSON, &pal::WOOD][n as usize % 3], None, n)),
    ("shop", |n| decor::shop(150, 72, [&pal::GREEN, &pal::PLUM, &pal::CRIMSON][n as usize % 3], 0xffd884, n as u32 % 5, n)),
    ("awning", |n| decor::awning(150, [&pal::GREEN, &pal::CRIMSON, &pal::BLUE][n as usize % 3])),
    ("street lamp", |_| decor::street_lamp(130, true)),
    ("hydrant", |_| decor::hydrant()),
    ("bench", |_| decor::bench(84)),
    ("bin", |_| decor::bin(&pal::GREEN)),
    ("dumpster", |_| decor::dumpster()),
    ("poster", decor::poster),
    ("aircon", |_| decor::aircon()),
    ("roof tank", |_| decor::roof_tank()),
    ("antenna", |_| decor::antenna(64)),
    ("parked car", |n| decor::parked([&pal::TEAL, &pal::CRIMSON, &pal::STRAW][n as usize % 3])),
    ("stairs", |_| decor::stairs(150, 120, &pal::WOOD)),
    ("painting", |n| decor::painting(46, 34, n)),
    ("shelf", |n| decor::shelf(90, n)),
    ("bookcase", |n| decor::bookcase(60, 90, n)),
    ("cupboards", |_| decor::cupboards(110, &pal::TEAL)),
    ("counter", |_| decor::counter(110, &pal::WOOD)),
    ("stove", |_| decor::stove()),
    ("bed", |_| decor::bed(110, &pal::CRIMSON)),
    ("wardrobe", |_| decor::wardrobe()),
    ("clock", |_| decor::clock(true)),
    ("standing clock", |_| decor::clock(false)),
    ("hanging lamp", |_| decor::hanging_lamp(60, &pal::CRIMSON)),
    ("fireplace", |_| decor::fireplace()),
    ("radiator", |_| decor::radiator()),
    ("sink", |_| decor::sink()),
    ("toilet", |_| decor::toilet()),
    ("pot plant", decor::pot_plant),
    ("television", |_| decor::television()),
    ("cobweb", |_| decor::cobweb(34)),
    ("vessel", |_| decor::vessel(92, 140, &pal::STEEL)),
    ("console", |n| decor::console(120, 58, n)),
    ("fan", |_| decor::fan_blades(60)),
    ("gear", |_| decor::gear(64, 12, &pal::BRASS)),
    ("truss", |_| decor::truss(240, 18, &pal::IRON)),
    ("furnace", |_| decor::furnace(150, 150)),
    ("warning sign", |n| decor::warning(n as u32 % 4)),
    ("locker", |n| decor::locker(&pal::TEAL, n)),
    ("specimen", |n| decor::specimen(120, [0x6ae08a, 0xe0a04a, 0x6ab8f0][n as usize % 3], n as u32 % 4)),
    ("screen", |n| decor::screen(64, 42, n as u32 % 5, 0x62e08a, n)),
    ("computer", |n| decor::rack(104, n)),
    ("lab table", |n| decor::lab_table(150, n)),
    ("whiteboard", |n| decor::whiteboard(100, 58, n)),
    ("robot arm", |_| decor::robot_arm()),
    ("pipe", |_| decor::pipe(200, 14, &pal::STEEL, true)),
    ("standing pipe", |_| decor::pipe(160, 14, &pal::STEEL, false)),
    ("outlet", |_| decor::outlet(60)),
    ("railing", |_| decor::railing(200, &pal::STEEL)),
    ("rungs", |_| decor::rungs(160)),
    ("brazier", |_| decor::brazier()),
    ("rat", |_| decor::rat()),
    ("stock", |n| decor::stock(80, 76, n)),
    ("tombstone", |n| decor4::tombstone(n % 4, n)),
    ("crypt", |_| decor4::crypt(200, 150)),
    ("iron fence", |_| decor4::iron_fence(160)),
    ("iron gate", |_| decor4::gate(150, "")),
    ("coffin", |n| decor4::coffin(n % 2 == 1)),
    ("ghost", decor4::ghost),
    ("bat", |n| decor4::bat(n % 2 == 0)),
    ("candles", |_| decor4::candles()),
    ("chandelier", |_| decor4::chandelier(110, 30)),
    ("portrait", decor4::portrait),
    ("organ", |_| decor4::organ(180, 180)),
    ("cauldron", |n| decor4::cauldron([0x7ae04a, 0xc06af0, 0x4ac8e0][n as usize % 3])),
    ("armour", |_| decor4::armour()),
    ("stained glass", |n| decor4::stained(56, 110, n)),
    ("archway", |_| decor4::archway(110, 130, &decor4::ASHLAR, 0x17131e)),
    ("banner", |n| decor4::banner(110, [&pal::CRIMSON, &pal::BLUE, &pal::GREEN, &pal::PLUM][n as usize % 4], n % 3)),
    ("throne", |_| decor4::throne()),
    ("portcullis", |_| decor4::portcullis(90, 110)),
    ("weapon rack", |n| decor4::arms(90, n)),
    ("shield", |n| decor4::shield([&pal::CRIMSON, &pal::BLUE, &pal::GREEN][n as usize % 3])),
    ("feast", |_| decor4::feast(220)),
    ("cell", |_| decor4::cell(100, 110)),
    ("gibbet", |_| decor4::gibbet(40)),
    ("pillory", |_| decor4::pillory()),
    ("wall torch", |_| decor4::wall_torch()),
    ("campfire", |_| decor4::campfire()),
    ("trebuchet", |_| decor4::trebuchet()),
    ("palm", |n| decor4::palm(160 + n % 70, n)),
    ("thicket", |n| decor4::thicket(120, 56, n)),
    ("parrot", |n| decor4::parrot(n % 2 == 0)),
    ("stone head", |_| decor4::stone_head(170)),
    ("totem", |n| decor4::totem(2 + n % 3)),
    ("idol", |_| decor4::idol()),
    ("spikes", |_| decor4::spikes(96, 30)),
    ("leaf hut", |_| decor4::leaf_hut(130, 110)),
    ("vent", |n| decor4::vent(60, 64, n)),
    ("drill", |_| decor4::drill(200)),
    ("helicopter", |n| decor4::helicopter([&pal::CRIMSON, &pal::TEAL, &pal::STRAW][n as usize % 3])),
    ("seismograph", |_| decor4::seismograph()),
    ("porthole", |_| decor5::porthole(52)),
    ("wide window", |_| decor5::panorama(230, 66)),
    ("airlock", |n| decor5::airlock([&pal::ORANGE, &pal::CRIMSON, &pal::TEAL][n as usize % 3])),
    ("space suit", |n| decor5::space_suit([&decor::WHITEWASH, &pal::ORANGE][n as usize % 2])),
    ("sleep pod", decor5::sleep_pod),
    ("hydroponics", |n| decor5::hydroponics(140, n)),
    ("solar wing", |_| decor5::solar_wing(220, 96)),
    ("nozzle", |_| decor5::nozzle(90, 80, false)),
    ("rocket", |n| decor5::rocket(300, [&pal::CRIMSON, &pal::BLUE, &pal::ORANGE][n as usize % 3])),
    ("satellite", |_| decor5::satellite()),
    ("ring station", |_| decor5::station_ring(230)),
    ("asteroid", |n| decor5::asteroid(50 + n % 50, n)),
    ("coral", |n| decor5::coral(90, 80, SEA[n as usize % 5], n)),
    ("brain coral", |n| decor5::brain_coral(74, 48, SEA[n as usize % 5], n)),
    ("sea fan", |n| decor5::sea_fan(78, 84, SEA[n as usize % 5], n)),
    ("anemone", |n| decor5::anemone(56, 42, SEA[n as usize % 5], n)),
    ("kelp", |n| decor5::kelp(150 + n % 110, n)),
    ("starfish", |n| decor5::starfish(SEA[n as usize % 5])),
    ("clam", |n| decor5::clam(SEA[n as usize % 5])),
    ("jellyfish", |n| decor5::jelly(SEA[n as usize % 5], n)),
    ("shark", |_| decor5::shark()),
    ("whale bones", |_| decor5::whale_bones(340)),
    ("amphora", decor5::amphora),
    ("submarine", |_| decor5::submarine()),
    ("desk", decor5::desk),
    ("water cooler", |_| decor5::cooler()),
    ("copier", |_| decor5::copier()),
    ("lift", |n| decor5::lift_doors(n % 20)),
    ("portable loo", |_| decor5::loo()),
    ("pallet", decor5::pallet),
    ("window lift", |_| decor5::window_lift(130, 120)),
    ("blimp", |_| places4::blimp()),
    ("cat", |_| places4::cat()),
    ("mouse hole", |_| decor5::mouse_hole(46, 52)),
    ("flower pot", |_| places4::flower_pot(150, 130)),
    ("big clock", |_| decor5::big_clock(240)),
    ("cookbook", |n| decor5::cookbook(150, 210, [&pal::CRIMSON, &pal::TEAL, &pal::PLUM][n as usize % 3], &[["SOUP", "FOR", "ALL"], ["PIE", "AND", "WHY"], ["RAW", "BUT", "OK"]][n as usize % 3])),
    ("utensils", |_| decor5::utensils(170, 390)),
    ("knife", |_| decor5::knife(250, 26)),
    ("pan", |n| decor5::pan(110, 236, [&pal::IRON, &pal::BRASS][n as usize % 2])),
    ("kettle", |n| decor5::kettle(210, 230, [&pal::TEAL, &pal::CRIMSON][n as usize % 2])),
    ("soup pot", |n| decor5::soup_pot(300, 230, [&pal::CRIMSON, &pal::BLUE][n as usize % 2])),
    ("toaster", |n| decor5::toaster(230, 170, [&pal::CRIMSON, &pal::TEAL][n as usize % 2])),
    ("mug", |n| decor5::mug(280, 190, [&pal::TEAL, &pal::CRIMSON, &pal::BLUE][n as usize % 3], ["MONDAY", "HOT", "MINE"][n as usize % 3])),
    ("cereal", |_| decor5::cereal(250, 370)),
    ("milk carton", |_| decor5::carton(130, 310, &pal::BLUE, "MILK")),
    ("loaf", |_| decor5::loaf(280, 200)),
    ("butter", |_| decor5::butter(170, 84)),
    ("egg", |n| decor5::egg(76, 100, &decor::SAND, n % 2 == 0)),
    ("cream cake", |_| places4::cream_cake(300, 210)),
    ("wine bottle", |_| decor5::wine(100, 330)),
    ("spice jar", |n| decor5::spice(96, 140, ["SALT", "CHILI", "MOSS", "DUST"][n as usize % 4], [&decor::WHITEWASH, &pal::CRIMSON, &pal::GREEN, &pal::TAN][n as usize % 4])),
];

/// Whatever grows in the sea is colourful.
const SEA: [&[u32; 5]; 5] = [&decor5::CORAL, &decor2::VIOLET, &pal::BRASS, &decor2::AQUA, &pal::ORANGE];

/// What one of them looks like. Painted when somebody wants to see it, and only once.
pub fn decor_pic(k: usize) -> &'static Arc<Sprite> {
    static ALL: OnceLock<Vec<OnceLock<Arc<Sprite>>>> = OnceLock::new();
    ALL.get_or_init(|| DECOR.iter().map(|_| OnceLock::new()).collect())[k].get_or_init(|| Arc::new(DECOR[k].1(0)))
}

/// A piece of a wall in the back, by what one writes behind its numbers: `bricks brown`.
pub fn wall_pic(value: &str) -> Option<Arc<Sprite>> {
    static ALL: Mutex<BTreeMap<String, Option<Arc<Sprite>>>> = Mutex::new(BTreeMap::new());
    let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = all.get(value) {
        return p.clone();
    }
    let p = wall(&mut Words::of(value)).ok().map(|(coat, _)| {
        let mut s = Sprite::new(16, 16);
        for y in 0..16 {
            for x in 0..16 {
                s.put(x, y, mix(coat(x + 36, y + 36) & 0xff_ffff, 0xffffff, 0.12).max(1), Mat::Wood);
            }
        }
        Arc::new(s)
    });
    all.insert(value.to_string(), p.clone());
    p
}

/// A small picture of steam, a flame and so on.
pub fn air_pic(key: &str) -> Option<&'static Arc<Sprite>> {
    static ALL: OnceLock<Vec<Arc<Sprite>>> = OnceLock::new();
    let i = AIRS.iter().position(|a| a.0 == key)?;
    let paint = |a: &(&str, &[(char, u32)], [&str; 14])| Arc::new(Pix::new(14, 14, Mat::Wood).art(0, 0, a.1, &a.2).done());
    ALL.get_or_init(|| AIRS.iter().map(paint).collect()).get(i)
}

const AIRS: [(&str, &[(char, u32)], [&str; 14]); 7] = [
    (
        "steam",
        &[('w', 0xf4f4fa), ('g', 0xc4c4d2), ('d', 0x9494aa)],
        [
            "....d.....d...",
            "...d..d....d..",
            "...g...d...g..",
            "....g..g..g...",
            ".....g.g..g...",
            ".....g..g..g..",
            "....g...g...g.",
            "...w...g....g.",
            "...w...w...w..",
            "....w...w.w...",
            ".....w..w.w...",
            ".....w..w..w..",
            "....w..w...w..",
            "..............",
        ],
    ),
    (
        "smoke",
        &[('d', 0x4c4758), ('g', 0x7c768a), ('w', 0xa49eb2)],
        [
            "......dddd....",
            ".....dggggd...",
            "....dggwggd...",
            "....dgggggd...",
            "..ddddgggd....",
            ".dggggdddd....",
            ".dgwggggd.....",
            ".dggggggd.....",
            "..dggggdddd...",
            "...ddddggggd..",
            ".....dgwgggd..",
            ".....dgggggd..",
            "......ddddd...",
            "..............",
        ],
    ),
    (
        "sparks",
        &[('y', 0xffe678), ('o', 0xff9e32), ('r', 0xe06426)],
        [
            "......y.......",
            "......o....y..",
            "..y..yoy..yoy.",
            ".yoy..o....y..",
            "..y...y.......",
            ".......r......",
            "....r.....o...",
            "..o...y.......",
            ".....yoy...r..",
            "...r..y.......",
            "..........y...",
            ".y...r...yoy..",
            "yoy.......y...",
            ".y............",
        ],
    ),
    (
        "drips",
        &[('b', 0x5aa4e4), ('l', 0xc4e4ff), ('d', 0x3f78b8)],
        [
            "dddddddddddddd",
            ".bb.....b.....",
            ".bb.....b...b.",
            "..b...........",
            "..............",
            "....b.........",
            "...bbb........",
            "...lbb.....b..",
            "...bbb....bbb.",
            "....b.....lbb.",
            "..........bbb.",
            ".......b...b..",
            "......lbb.....",
            ".......b......",
        ],
    ),
    (
        "bubbles",
        &[('b', 0x9cd4f2), ('l', 0xffffff)],
        [
            ".........bbb..",
            "........b...b.",
            "........b.l.b.",
            "..bb....b...b.",
            ".b..b....bbb..",
            ".b..b.........",
            "..bb....bb....",
            ".......b..b...",
            "....bb.b..b...",
            "...b..b.bb....",
            "...b.l.b......",
            "...b...b.bb...",
            "....bbb..bb...",
            "..............",
        ],
    ),
    (
        "flame",
        &[('r', 0xd84c1e), ('o', 0xff8c2a), ('y', 0xffda5c), ('w', 0xfff4c4)],
        [
            "......r.......",
            ".....rr.......",
            ".....ror...r..",
            "....roor..rr..",
            "....roorr.ror.",
            "...roooorroor.",
            "..r.oyyoooor..",
            "..rooyyyyoor..",
            ".rooyywyyoor..",
            ".rooywwwyyor..",
            ".rooywwwwyor..",
            "..roywwwwyor..",
            "...rooyyyor...",
            "....rrrrrr....",
        ],
    ),
    (
        "waterfall",
        &[('b', 0x4c9ae0), ('l', 0xacdafc), ('w', 0xf4fbff), ('d', 0x2f70b4)],
        [
            "..bblbbdblbb..",
            "..bblbbdblbb..",
            "..dblbbbblbd..",
            "..dblbbbblbd..",
            "..bbbbldbbbb..",
            "..bbbbldbbbb..",
            "..blbbbdbblb..",
            "..blbbbbbblb..",
            "..blbdbbbbbb..",
            "..bbbdblbbbb..",
            ".wbbbbblbbbbw.",
            "wlwwbwblwbwwlw",
            "lwwlwwwwwlwwwl",
            ".lwwwlwwlwwwl.",
        ],
    ),
];

/// What letters of a drawn map stand for if nobody says anything else.
pub const USUAL: [(char, &str); 12] = [
    ('#', "rock"),
    ('=', "planks"),
    ('%', "soil"),
    ('b', "brick"),
    ('c', "concrete"),
    ('m', "plate"),
    ('i', "ice"),
    ('s', "dune"),
    ('t', "tiles"),
    ('~', "water"),
    ('!', "lava"),
    ('@', "start"),
];

/// The widest and highest a place can be.
const MOST: V2 = v2(8192.0, 4096.0);
/// Walls stand on both sides outside of what is written down.
const WALL: f32 = 64.0;

/// What one letter puts on the map.
#[derive(Clone, Debug, PartialEq)]
enum Tile {
    Land(Skin),
    Wet(u16),
    Start,
    Thing(&'static str, bool, bool),
    Decor(usize),
    Lamp(f32, [f32; 3], Beat),
}

pub fn skin(s: &str) -> Option<Skin> {
    let s = s.to_lowercase();
    let s = match s.as_str() {
        "grass" | "earth" | "dirt" => "soil",
        "stone" => "rock",
        "wood" => "planks",
        "metal" | "steel" => "plate",
        "bricks" => "brick",
        "yellow sand" | "beach" => "dune",
        "red sand" | "sandstone" => "sand",
        "red box" => "boxred",
        "blue box" => "boxblue",
        "yellow box" => "boxyellow",
        "autumn grass" => "autumn",
        "crystals" => "crystal",
        "castle" => "ashlar",
        "ruins" | "temple" => "ruin",
        "coral" => "reef",
        "panels" => "panel",
        "rug" => "carpet",
        "embers" => "ember",
        other => other,
    };
    Skin::ALL.into_iter().find(|k| k.name() == s)
}

fn no_skin(s: &str) -> String {
    format!("There is no ground called \"{s}\"{}", did_you_mean(s, Skin::ALL.map(Skin::name)))
}

fn decor_no(s: &str) -> Option<usize> {
    let s = s.to_lowercase();
    DECOR.iter().position(|d| d.0 == s)
}

fn beat(w: &mut Words) -> Beat {
    let all: [(&[&str], Beat); 6] = [
        (&["steady"], Beat::Steady),
        (&["flicker", "flickers", "flame"], Beat::Flicker),
        (&["blink", "blinks"], Beat::Blink(1.4)),
        (&["pulse", "pulses"], Beat::Pulse(3.0)),
        (&["faulty", "broken"], Beat::Faulty),
        (&["at night", "night"], Beat::Dusk),
    ];
    all.iter().find(|b| w.eat_any(b.0)).map_or(Beat::Steady, |b| b.1)
}

/// Bright enough to be seen in the dark, but not blinding.
fn lamp_light(w: &mut Words) -> [f32; 3] {
    glow(w.take(colour).unwrap_or(0xffcf8a), 0.8)
}

fn tile(value: &str, names: &Names) -> Result<Option<Tile>, String> {
    let mut w = Words::of(value);
    let t = if w.eat_any(&["nothing", "air", "empty"]) {
        return Ok(None);
    } else if w.eat("start") {
        Tile::Start
    } else if w.eat("thing") {
        let key = a_thing(&mut w, names)?;
        let (mut left, mut fixed) = (false, false);
        while !w.done() {
            if w.eat("left") {
                left = true;
            } else if w.eat("fixed") {
                fixed = true;
            } else {
                break;
            }
        }
        Tile::Thing(key, left, fixed)
    } else if w.eat("decor") {
        Tile::Decor(a_decor(&mut w, names)?)
    } else if w.eat_any(&["lamp", "light"]) {
        let r = w.number().unwrap_or(200.0).clamp(10.0, 800.0);
        let c = lamp_light(&mut w);
        Tile::Lamp(r, c, beat(&mut w))
    } else if let Some(s) = w.take(skin) {
        Tile::Land(s)
    } else if let Some(k) = w.take(|s| names.liquid(s)) {
        Tile::Wet(k)
    } else {
        let all = Skin::ALL.map(Skin::name);
        return Err(format!("A tile can't be \"{}\"{}", w.peek(), did_you_mean(w.peek(), all.into_iter().chain(["start", "thing", "decor", "lamp", "water", "lava", "nothing"]))));
    };
    if w.done() { Ok(Some(t)) } else { Err(format!("I don't understand \"{}\" at the end", w.rest())) }
}

/// How one letter of a drawn map looks to whoever is drawing it.
#[derive(Clone)]
pub enum Swatch {
    Nothing,
    Ground(Skin),
    Liquid(u32),
    Start,
    /// How far it shines, and in which colour.
    Lamp(f32, u32),
    /// A thing or a decoration, as large as it is, with its foot at the bottom of its tile.
    Picture(Arc<Sprite>),
}

/// What all letters of a map look like, the ones it explains itself first.
pub fn swatches(s: &Section, names: &Names, paint: &dyn Fn(&str) -> Option<Arc<Sprite>>, wet: &[crate::game::liquid::Liquid]) -> Vec<(char, Swatch)> {
    let look = |t: Option<Tile>| match t {
        None => Swatch::Nothing,
        Some(Tile::Land(k)) => Swatch::Ground(k),
        Some(Tile::Wet(k)) => Swatch::Liquid(wet.get(k as usize).map_or(0, |l| l.color)),
        Some(Tile::Start) => Swatch::Start,
        Some(Tile::Lamp(r, c, _)) => {
            let c = c.map(|x| (x * 255.0).clamp(0.0, 255.0) as u32);
            Swatch::Lamp(r, c[0] << 16 | c[1] << 8 | c[2])
        }
        Some(Tile::Thing(key, left, _)) => paint(key).map_or(Swatch::Nothing, |p| Swatch::Picture(if left { Arc::new(p.mirrored()) } else { p })),
        Some(Tile::Decor(k)) => Swatch::Picture(decor_pic(k).clone()),
    };
    let mut all: Vec<(char, Swatch)> = Vec::new();
    for set in s.sets.iter().filter(|x| x.key.starts_with("tile ") && x.key != "tile size") {
        let Some(c) = set.which().chars().next() else { continue };
        let new = look(tile(&set.value, names).unwrap_or(None));
        match all.iter_mut().find(|x| x.0 == c) {
            Some(old) => old.1 = new,
            None => all.push((c, new)),
        }
    }
    for (c, what) in USUAL {
        if !all.iter().any(|x| x.0 == c) {
            all.push((c, look(tile(what, names).unwrap_or(None))));
        }
    }
    all
}

/// A thing for a place. Decorations have names as well, and it is easy to mix them up.
fn a_thing(w: &mut Words, names: &Names) -> Result<&'static str, String> {
    let word = w.peek().to_string();
    let other = w.clone().take(decor_no).is_some();
    names.an_item(w).map_err(|e| if other { format!("\"{word}\" is a decoration. Write decor instead of thing") } else { e })
}

fn a_decor(w: &mut Words, names: &Names) -> Result<usize, String> {
    let word = w.peek().to_string();
    let other = w.clone().take(|s| names.item(s)).is_some();
    w.take(decor_no).ok_or_else(|| if other { format!("\"{word}\" is an item. Write thing instead of decor") } else { no_decor(&word) })
}

fn no_decor(s: &str) -> String {
    format!("There is no decoration called \"{s}\"{}", did_you_mean(s, DECOR.iter().map(|d| d.0)))
}

/// Rectangles that together cover all cells with the same number. 0 is left out.
fn boxes(cells: &[u16], w: usize, h: usize) -> Vec<(u16, usize, usize, usize, usize)> {
    let mut left = cells.to_vec();
    let mut all = Vec::new();
    for y in 0..h {
        let mut x = 0;
        while x < w {
            let k = left[y * w + x];
            if k == 0 {
                x += 1;
                continue;
            }
            let mut x1 = x + 1;
            while x1 < w && left[y * w + x1] == k {
                x1 += 1;
            }
            let mut y1 = y + 1;
            while y1 < h && (x..x1).all(|i| left[y1 * w + i] == k) {
                y1 += 1;
            }
            for j in y..y1 {
                left[j * w + x..j * w + x1].fill(0);
            }
            all.push((k, x, y, x1, y1));
            x = x1;
        }
    }
    all
}

/// How deep below its rim a drawn liquid stands.
const RIM: f32 = 6.0;

struct Drawn {
    cells: Vec<u16>,
    w: usize,
    h: usize,
    tiles: Vec<Tile>,
    /// Pixels per letter.
    n: f32,
}

/// Take the drawn map apart.
fn draw(s: &Section, names: &Names, notes: &mut Notes) -> Option<Drawn> {
    let mut kinds: HashMap<char, Option<u16>> = HashMap::new();
    let mut tiles: Vec<Tile> = Vec::new();
    let mut sort = |t: Option<Tile>| {
        t.map(|t| match tiles.iter().position(|x| *x == t) {
            Some(i) => i as u16 + 1,
            None => {
                tiles.push(t);
                tiles.len() as u16
            }
        })
    };
    for (c, what) in USUAL {
        kinds.insert(c, sort(tile(what, names).unwrap_or(None)));
    }
    for set in s.sets.iter().filter(|x| x.key.starts_with("tile ") && x.key != "tile size") {
        let mut c = set.which().chars();
        let (Some(c), None) = (c.next(), c.next()) else {
            notes.add(set.line, format!("\"{}\" has to be a single letter of the map", set.which()));
            continue;
        };
        match tile(&set.value, names) {
            Ok(t) => {
                kinds.insert(c, sort(t));
            }
            Err(e) => {
                notes.add(set.line, e);
                // One complaint is enough.
                kinds.entry(c).or_insert(None);
            }
        }
    }
    let (w, h) = (s.rows.iter().map(|r| r.1.chars().count()).max()?, s.rows.len());
    let mut sh = Sheet { s, notes };
    let n = sh.num("tile size", 8.0, 128.0).unwrap_or(32.0).round();
    if w == 0 || w as f32 * n > MOST.x - WALL * 2.0 || h as f32 * n > MOST.y {
        notes.add(s.rows[0].0, format!("This map is too large. {} letters wide and {} lines high is the most", ((MOST.x - WALL * 2.0) / n) as i32, (MOST.y / n) as i32));
        return None;
    }
    let mut cells = vec![0u16; w * h];
    let mut strange = String::new();
    for (y, (line, row)) in s.rows.iter().enumerate() {
        for (x, c) in row.trim_end().chars().enumerate().filter(|c| !matches!(c.1, ' ' | '.')) {
            match kinds.get(&c) {
                Some(k) => cells[y * w + x] = k.unwrap_or(0),
                None if !strange.contains(c) => {
                    strange.push(c);
                    notes.add(*line, format!("Nobody said what {c} stands for. Write something like: tile {c} = brick"));
                }
                None => {}
            }
        }
    }
    Some(Drawn { cells, w, h, tiles, n })
}

/// Everything that is written behind some corners: `0 10, 20 30, 40 50 rock`.
fn corners(value: &str, o: V2) -> Option<(Vec<(f32, f32)>, Words)> {
    let mut pts = Vec::new();
    for part in value.split(',') {
        let mut w = Words::of(part);
        let p = pair(&mut w)?;
        pts.push((p.0 + o.x, p.1 + o.y));
        if !w.done() {
            return Some((pts, w));
        }
    }
    Some((pts, Words::of("")))
}

fn four(w: &mut Words) -> Option<(f32, f32, f32, f32)> {
    let (a, b) = (pair(w)?, pair(w)?);
    Some((a.0, a.1, b.0, b.1))
}

/// Read a place.
pub fn read(s: &Section, key: &'static str, names: &Names, files: &Files, notes: &mut Notes) -> Option<Place> {
    let drawn = if s.rows.is_empty() { None } else { Some(draw(s, names, notes)?) };
    let mut sh = Sheet { s, notes };
    let known: Vec<&str> = FIELDS.iter().map(|f| f.0).chain(["smoke", "sparks", "drips", "bubbles", "flame", "waterfall"]).collect();
    sh.strangers(&known, &["tile"]);

    // ---- how large it is
    let walls = match s.set("walls") {
        Some(w) if yes(&w.value) == Some(false) => None,
        Some(w) => skin(&w.value).or_else(|| {
            sh.notes.add(w.line, no_skin(&w.value));
            Some(Skin::Rock)
        }),
        None => Some(Skin::Rock),
    };
    let o = v2(if walls.is_some() { WALL } else { 0.0 }, 0.0);
    let mut size = drawn.as_ref().map_or(v2(4096.0, 2048.0), |d| v2(d.w as f32, d.h as f32) * d.n);
    if let Some(set) = s.set("size") {
        match pair(&mut Words::of(&set.value)) {
            Some(p) => size = size.max(v2(p.0, p.1)).min(if drawn.is_some() { MOST } else { v2(p.0, p.1) }),
            None => sh.notes.add(set.line, "size needs two numbers: how wide, and how high"),
        }
        let most = v2(MOST.x - WALL * 2.0, MOST.y);
        if size.x > most.x || size.y > most.y {
            sh.notes.add(set.line, format!("That is too large. {} by {} is the most", most.x, most.y));
        }
        size = size.min(most);
    }
    size = size.max(v2(512.0, 384.0));
    let bounds = v2((size.x + o.x * 2.0).ceil(), size.y.ceil());

    let sky = s.set("sky").and_then(|set| {
        let name = also(&set.value, &OTHER_SKIES).unwrap_or(&set.value);
        let found = SKIES.iter().find(|k| k.0.eq_ignore_ascii_case(name));
        if found.is_none() {
            let all: Vec<&str> = SKIES.iter().map(|k| k.0).collect();
            let near = did_you_mean(&set.value, all.iter().copied());
            let near = if near.is_empty() { format!(", only {}", all.join(", ")) } else { near };
            sh.notes.add(set.line, format!("There is no sky called \"{}\"{near}", set.value));
        }
        found
    });
    let sky = sky.unwrap_or(&SKIES[4]);
    let mut m = Map::new(bounds, bounds.y * 0.75, bounds * 0.5, sky.1);
    m.ambient = sky.2;
    m.ambience = sky.3;
    m.room = sky.4;
    let mut start = None;

    // ---- the drawn part
    if let Some(d) = &drawn {
        lay(d, o, sh.yes("smooth") == Some(true), &mut m, &mut start);
    }

    // ---- the written part
    for set in &s.sets {
        let mut w = Words::of(&set.value);
        let mut bad = |t: &str| sh.notes.add(set.line, t);
        match set.key.as_str() {
            "ground" | "shape" => {
                let Some((pts, mut w)) = corners(&set.value, o) else {
                    bad("It needs corners with commas between them, and what it is made of: 0 1500, 900 1450, 2000 1500 soil");
                    continue;
                };
                let k = if w.done() { Skin::Soil } else { w.take(skin).unwrap_or_else(|| { bad(&no_skin(w.peek())); Skin::Soil }) };
                if set.key == "ground" {
                    let mut pts = pts;
                    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
                    pts.retain(|p| p.1 < bounds.y);
                    // From wall to wall, even if somebody left a gap.
                    if pts.len() < 2 || pts.windows(2).any(|p| p[1].0 - p[0].0 < 0.5) {
                        bad("The ground needs at least two corners next to each other, from left to right");
                        continue;
                    }
                    m.ground(&pts, bounds.y, k);
                } else if (3..=8).contains(&pts.len()) && convex(&pts) {
                    m.poly(&pts, k);
                } else {
                    bad("A shape needs 3 to 8 corners, one after the other around it, and no dents");
                }
            }
            "block" | "pool" | "room" => {
                let Some((x, y, wide, high)) = four(&mut w).filter(|q| q.2 >= 1.0 && q.3 >= 1.0) else {
                    bad("It needs four numbers first: left, top, width and height");
                    continue;
                };
                let a = (x + o.x, y + o.y, x + o.x + wide, y + o.y + high);
                match set.key.as_str() {
                    "block" => {
                        let k = if w.done() { Skin::Rock } else { w.take(skin).unwrap_or_else(|| { bad(&no_skin(w.peek())); Skin::Rock }) };
                        m.block(a.0, a.1, a.2, a.3, k);
                    }
                    "pool" => {
                        let k = if w.done() { Ok(0) } else { names.a_liquid(&mut w) };
                        match k {
                            Ok(k) => {
                                m.pool(a.0, a.2, a.1, a.3, k);
                            }
                            Err(e) => bad(&e),
                        }
                    }
                    _ => match wall(&mut w) {
                        Ok((paint, light)) => room(&mut m, a, light, 0, paint),
                        Err(e) => bad(&e),
                    },
                }
            }
            "lamp" => match pair(&mut w) {
                Some(p) => {
                    let r = w.number().unwrap_or(200.0).clamp(10.0, 800.0);
                    let c = lamp_light(&mut w);
                    let beat = beat(&mut w);
                    m.lamps.push(Lamp { p: v2(p.0, p.1) + o, r, c, beat });
                    if !w.done() {
                        bad(&format!("I don't understand \"{}\" at the end", w.rest()));
                    }
                }
                None => bad("lamp needs to know where: 400 1100 250 yellow"),
            },
            "thing" => {
                let key = match a_thing(&mut w, names) {
                    Ok(k) => k,
                    Err(e) => {
                        bad(&e);
                        continue;
                    }
                };
                let Some(p) = pair(&mut w) else {
                    bad("thing needs to know where it stands: thing = crate 700 1500");
                    continue;
                };
                let mut q = Prop { key, p: v2(p.0, p.1) + o, flip: false, fixed: false };
                while !w.done() {
                    if w.eat("left") {
                        q.flip = true;
                    } else if w.eat("fixed") {
                        q.fixed = true;
                    } else {
                        bad(&format!("I don't understand \"{}\" at the end", w.rest()));
                        break;
                    }
                }
                m.props.push(q);
            }
            "decor" => {
                let k = match a_decor(&mut w, names) {
                    Ok(k) => k,
                    Err(e) => {
                        bad(&e);
                        continue;
                    }
                };
                match pair(&mut w) {
                    Some(p) => decorate(&mut m, k, v2(p.0, p.1) + o, w.eat("front")),
                    None => bad("decor needs to know where it stands: decor = tree 700 1500"),
                }
            }
            "picture" => {
                let name = w.text_until_number();
                let Some(p) = pair(&mut w) else {
                    bad("picture needs to know where it stands: picture = statue.png 800 1500");
                    continue;
                };
                // Read like the picture of an item, only that nothing is made of it.
                let of = Section { sets: vec![Set { line: set.line, key: "picture".into(), raw: "picture".into(), value: name }], rows: vec![], rules: vec![], ..s.clone() };
                if let Some(d) = drawing(&of, files, None, sh.notes) {
                    let (pic, p) = (Arc::new(d.pic), v2(p.0, p.1) + o);
                    let front = w.eat("front");
                    let f = move || Sprite::clone(&pic);
                    if front {
                        m.set.draw_front(p.x as i32, p.y as i32, f);
                    } else {
                        m.set.draw(p.x as i32, p.y as i32, f);
                    }
                }
            }
            "steam" | "smoke" | "sparks" | "drips" | "bubbles" | "flame" | "waterfall" => match pair(&mut w) {
                Some(p) => {
                    let n = w.number();
                    let far = w.number();
                    let c = w.take(colour);
                    let p = v2(p.0, p.1) + o;
                    let (k, go, usual, every, usual_c) = match set.key.as_str() {
                        "steam" => (LiveK::Steam, v2(8.0, -74.0), 5.0, 3.2, 0xb8b8c4),
                        "smoke" => (LiveK::Smoke, v2(24.0, -170.0), 8.0, 7.0, 0x6a6478),
                        "sparks" => (LiveK::Sparks, v2(90.0, -90.0), 1.0, 2.6, 0),
                        "drips" => (LiveK::Drip, v2(0.0, 200.0), 1.5, 2.6, 0x7aa0b8),
                        "bubbles" => (LiveK::Bubbles, v2(0.0, -200.0), 5.0, 5.0, 0xb8dcec),
                        "flame" => (LiveK::Flame, V2::ZERO, 8.0, 1.0, 0),
                        _ => (LiveK::Fall, v2(0.0, 200.0), 16.0, 1.0, 0x6fb4e8),
                    };
                    let drop = far.or_else(|| w.number()).map_or(go, |h| v2(go.x, h.abs().clamp(10.0, 3000.0) * if go.y < 0.0 { -1.0 } else { 1.0 }));
                    m.lives.push(Live { k, p, go: drop, size: n.unwrap_or(usual).clamp(1.0, 60.0), every, c: c.unwrap_or(usual_c) });
                }
                None => bad("It needs to know where: 900 1500"),
            },
            _ => {}
        }
    }
    for x in [0.0, bounds.x - o.x].into_iter().take(if walls.is_some() { 2 } else { 0 }) {
        m.block(x, 0.0, x + o.x, bounds.y, walls.unwrap_or(Skin::Rock));
    }
    crowded(&mut m, s.line, sh.notes);

    // ---- everything else about it
    if let Some(set) = s.set("start") {
        match pair(&mut Words::of(&set.value)) {
            Some(p) => start = Some((v2(p.0, p.1) + o).min(bounds - v2(8.0, 8.0)).max(v2(8.0, 8.0))),
            None => sh.notes.add(set.line, "start needs two numbers: how far from the left, and how far from the top"),
        }
    }
    let x = start.map_or(bounds.x * 0.5, |p| p.x);
    // The ground below that point.
    let from = start.map_or(0.0, |p| p.y);
    let mut foot = bounds.y;
    let mut y = from;
    while y < bounds.y {
        if m.blocks.iter().any(|b| b.has(v2(x, y + 1.0))) {
            foot = y;
            break;
        }
        y += 4.0;
    }
    m.start = start.unwrap_or(v2(x, (foot - 90.0).max(90.0)));
    let far = if foot < bounds.y { foot } else { bounds.y * 0.75 };
    // Seen from below, the sky begins where the water ends.
    let far = if sky.0 == "reef" { m.pools.iter().map(|p| p.top).fold(far, f32::min) } else { far };
    m.horizon = sh.num("horizon", 0.0, 1e5).map_or(far, |h| h.min(bounds.y));
    m.card = Some(v2(m.start.x, (foot.min(bounds.y - 1.0) - 90.0).max(90.0)));
    m.gravity = sh.share("gravity", 5.0).unwrap_or(1.0);
    m.room = sh.share("echo", 1.0).unwrap_or(m.room);
    m.temp = sh.num("temperature", -150.0, 400.0).unwrap_or(20.0);
    m.clear = sh.share("clear water", 5.0).unwrap_or(1.0).max(0.2);
    if let Some(set) = s.set("light") {
        let mut w = Words::of(&set.value);
        let k = w.number().map_or(1.0, |x| (if x > 3.0 || set.value.contains('%') { x / 100.0 } else { x }).clamp(0.02, 1.4));
        match (w.take(colour), w.done()) {
            (Some(c), _) => m.ambient = glow(c, k).map(|x| x.max(0.03)),
            (None, true) => m.ambient = [k; 3],
            _ => sh.notes.add(set.line, format!("There is no colour called {}{}", w.peek(), did_you_mean(w.peek(), COLOURS.iter().map(|c| c.0)))),
        }
    }
    if let Some(set) = s.set("sound") {
        match sound(&set.value) {
            Some(x) if x.looped() => m.ambience = x,
            Some(_) => sh.notes.add(set.line, "That sound is over at once. Take one that goes on, like Wind, Birds, Cave, City or Sea"),
            None => sh.notes.add(set.line, no_sound(&set.value)),
        }
    }
    if let Some(set) = s.set("weather") {
        let mut w = Words::of(&set.value);
        let all: [(&[&str], AirK, f32, u32, bool); 6] = [
            (&["snow", "snowing"], AirK::Snow, 0.4, 0xf2f8ff, false),
            (&["rain", "raining"], AirK::Rain, 0.2, 0x8c9ccc, false),
            (&["leaves"], AirK::Leaves, 0.12, 0xd88a38, false),
            (&["dust", "motes"], AirK::Motes, 0.2, 0xf0d8a8, true),
            (&["fireflies"], AirK::Fireflies, 0.12, 0xf0f080, true),
            (&["embers"], AirK::Embers, 0.3, 0xff9a3a, true),
        ];
        match all.iter().find(|a| w.eat_any(a.0)) {
            Some(a) => {
                let n = w.number().map_or(a.2, |x| if x > 1.0 { x / 100.0 } else { x }).clamp(0.0, 1.0);
                let wind = w.number().unwrap_or(16.0).clamp(-300.0, 300.0);
                m.air.push(Air { k: a.1, n, wind, c: w.take(colour).unwrap_or(a.3), inside: a.4 });
            }
            None if yes(&set.value) == Some(false) || w.eat_any(&["none", "clear", "nothing"]) => {}
            None => sh.notes.add(set.line, format!("There is no weather called \"{}\"{}", w.peek(), did_you_mean(w.peek(), all.iter().map(|a| a.0[0])))),
        }
    }
    if let Some(set) = s.set("furniture") {
        match files.iter().find(|f| f.0.eq_ignore_ascii_case(&set.value)) {
            Some((_, data)) => m.stuff = Some(Arc::new(data.clone())),
            None => sh.notes.add(set.line, format!("There is no file called {} in the folder of this mod", set.value)),
        }
    }
    if m.blocks.len() <= 2 && walls.is_some() {
        sh.notes.add(s.line, "There is no ground yet. Draw a map with | bars |, or write \"ground =\" or \"block =\"");
    }
    let short = key.rsplit('/').next().unwrap_or(key);
    let name = keep(&sh.text("name", 32).unwrap_or_else(|| title_of(short)));
    let desc = keep(&sh.text("about", 160).unwrap_or_default());
    Some(Place { key, name, desc, wild: false, make: Arc::new(move |_| m.clone()) })
}

/// Do these corners go around without a dent?
fn convex(p: &[(f32, f32)]) -> bool {
    let n = p.len();
    let turn = |i: usize| {
        let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
        (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0)
    };
    let all: Vec<f32> = (0..n).map(turn).collect();
    let area: f32 = (0..n).map(|i| p[i].0 * p[(i + 1) % n].1 - p[(i + 1) % n].0 * p[i].1).sum::<f32>().abs() * 0.5;
    area > 8.0 && (all.iter().all(|&t| t > 0.0) || all.iter().all(|&t| t < 0.0))
}

/// Only so many blocks can meet in one spot. Leave out what is too much.
fn crowded(m: &mut Map, line: usize, notes: &mut Notes) {
    let (cols, rows) = ((m.bounds.x / CHUNK as f32).ceil() as i32, (m.bounds.y / CHUNK as f32).ceil() as i32);
    let mut n = vec![0u16; (cols * rows).max(1) as usize];
    let before = m.blocks.len();
    m.blocks.retain(|b| {
        let a = b.aabb().grow(20.0);
        let cell = |v: f32, most: i32| ((v / CHUNK as f32).floor() as i32).clamp(0, most - 1);
        let (x0, x1, y0, y1) = (cell(a.lo.x, cols), cell(a.hi.x, cols), cell(a.lo.y, rows), cell(a.hi.y, rows));
        let all = (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (y * cols + x) as usize));
        let full = all.clone().any(|i| n[i] >= 250);
        if !full {
            all.for_each(|i| n[i] += 1);
        }
        !full
    });
    if m.blocks.len() < before {
        notes.add(line, format!("There are too many blocks in one spot. {} of them are left out", before - m.blocks.len()));
    }
    let most = 6000;
    if m.blocks.len() > most {
        notes.add(line, format!("There are too many blocks. Only the first {most} count"));
        m.blocks.truncate(most);
    }
    m.props.truncate(400);
    m.lamps.truncate(400);
    m.lives.truncate(300);
}

/// A decoration, and the light that goes with some of them.
fn decorate(m: &mut Map, k: usize, p: V2, front: bool) {
    let (name, art) = DECOR[k];
    let n = (hash2(p.x as i32, p.y as i32, k as u32 + 77) * 1000.0) as i32;
    let f = move || art(n);
    if front {
        m.set.draw_front(p.x as i32, p.y as i32, f);
    } else {
        m.set.draw(p.x as i32, p.y as i32, f);
    }
    let light = match name {
        "street lamp" => Some((v2(10.0, -114.0), 230.0, Beat::Steady)),
        "hanging lamp" => Some((v2(0.0, -8.0), 190.0, Beat::Steady)),
        "fireplace" | "brazier" => Some((v2(0.0, -24.0), 170.0, Beat::Flicker)),
        "lit window" | "shop" => Some((v2(0.0, -24.0), 110.0, Beat::Steady)),
        "furnace" => Some((v2(0.0, -40.0), 200.0, Beat::Pulse(3.0))),
        "jack" => Some((v2(0.0, -14.0), 80.0, Beat::Flicker)),
        "chandelier" => Some((v2(0.0, -38.0), 240.0, Beat::Flicker)),
        "candles" => Some((v2(0.0, -42.0), 110.0, Beat::Flicker)),
        "wall torch" => Some((v2(0.0, -27.0), 180.0, Beat::Flicker)),
        "campfire" => Some((v2(0.0, -16.0), 210.0, Beat::Flicker)),
        "cauldron" => Some((v2(0.0, -10.0), 120.0, Beat::Flicker)),
        "idol" => Some((v2(0.0, -50.0), 120.0, Beat::Pulse(3.0))),
        "hydroponics" => Some((v2(0.0, -56.0), 150.0, Beat::Steady)),
        _ => None,
    };
    if let Some((d, r, beat)) = light {
        m.lamps.push(Lamp { p: p + d, r, c: if name == "hydroponics" { [0.5, 0.24, 0.56] } else { [0.85, 0.62, 0.36] }, beat });
    }
}

type Coat = Box<dyn Fn(i32, i32) -> u32 + Send + Sync>;

/// `bricks brown 60%`: how a wall in the back is painted, and how bright the room is.
fn wall(w: &mut Words) -> Result<(Coat, [f32; 3]), String> {
    const ALL: [&str; 16] = ["bricks", "boards", "planks", "paper", "dots", "flowers", "diamonds", "tiles", "plaster", "plates", "wavy", "rough", "stones", "glyphs", "panels", "plain"];
    let word = w.peek().to_lowercase();
    let Some(k) = ALL.iter().position(|p| *p == word || p.trim_end_matches('s') == word) else {
        return Err(format!("There is no pattern called \"{word}\"{}", did_you_mean(&word, ALL)));
    };
    w.skip();
    let c = w.take(colour);
    let r = shades(c.unwrap_or(match k {
        0 => 0x9c4636,
        1 | 2 => 0x946340,
        9 | 10 => 0x6d7489,
        11 => 0x716f79,
        12 => 0xa89e90,
        13 => 0x969470,
        14 => 0xa8b2c4,
        _ => 0xd8d6d8,
    }));
    let light = w.number().map_or(0.8, |x| (if x > 3.0 { x / 100.0 } else { x }).clamp(0.02, 1.4));
    let light = glow(w.take(colour).unwrap_or(0xffffff), light);
    if !w.done() {
        return Err(format!("I don't understand \"{}\" at the end", w.rest()));
    }
    let coat: Coat = match k {
        0 => Box::new(move |x, y| decor::bricks(x, y, &r, 0.6)),
        1 => Box::new(move |x, y| decor::boards(x, y, &r, 0.6, true)),
        2 => Box::new(move |x, y| decor::boards(x, y, &r, 0.6, false)),
        3..=6 => Box::new(move |x, y| decor::paper(x, y, &r, k as u32 - 3, 0.72)),
        7 => Box::new(move |x, y| decor::tiles(x, y, 12, &r, 0.7)),
        8 => Box::new(move |x, y| decor::plaster(x, y, &r, 0.7)),
        9 => Box::new(move |x, y| decor::plates(x, y, &r, 0.62)),
        10 => Box::new(move |x, y| decor::wavy(x, y, &r, 0.62)),
        11 => Box::new(move |x, y| decor::rough(x, y, &r, 0.52)),
        12 => Box::new(move |x, y| decor4::ashlar(x, y, &r, 0.6)),
        13 => Box::new(move |x, y| decor4::glyphs(x, y, &r, 0.6)),
        14 => Box::new(move |x, y| decor4::panels(x, y, &r, 0.66)),
        _ => Box::new(move |x, y| decor::paper(x, y, &r, 4, 0.72)),
    };
    Ok((coat, light))
}

/// Turn the drawn map into ground, pools and everything else that is on it.
fn lay(d: &Drawn, o: V2, smooth: bool, m: &mut Map, start: &mut Option<V2>) {
    let (w, h, n) = (d.w, d.h, d.n);
    let of = |x: i32, y: i32| -> Option<&Tile> {
        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
            return None;
        }
        d.cells[y as usize * w + x as usize].checked_sub(1).map(|k| &d.tiles[k as usize])
    };
    let land = |x: i32, y: i32| match of(x, y) {
        Some(Tile::Land(s)) => Some(*s),
        _ => None,
    };
    let only = |f: &dyn Fn(&Tile) -> bool| -> Vec<u16> { d.cells.iter().map(|&c| if c > 0 && f(&d.tiles[c as usize - 1]) { c } else { 0 }).collect() };
    let at = |x: usize, y: usize| o + v2(x as f32, y as f32) * n;
    for (k, x0, y0, x1, y1) in boxes(&only(&|t| matches!(t, Tile::Land(_))), w, h) {
        if let Tile::Land(s) = d.tiles[k as usize - 1] {
            let (a, b) = (at(x0, y0), at(x1, y1));
            m.block(a.x, a.y, b.x, b.y, s);
        }
    }
    if smooth {
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let Some(s) = land(x, y + 1).filter(|_| of(x, y).is_none() && land(x, y - 1).is_none()) else { continue };
                let (a, b) = (at(x as usize, y as usize), at(x as usize + 1, y as usize + 1));
                match (land(x - 1, y).is_some(), land(x + 1, y).is_some()) {
                    (true, false) => m.poly(&[(a.x, a.y), (b.x, b.y), (a.x, b.y)], s),
                    (false, true) => m.poly(&[(b.x, a.y), (b.x, b.y), (a.x, b.y)], s),
                    _ => m,
                };
            }
        }
        // The same from below, for everything that hangs over.
        for y in 1..h as i32 {
            for x in 0..w as i32 {
                let Some(s) = land(x, y - 1).filter(|_| of(x, y).is_none() && land(x, y + 1).is_none()) else { continue };
                let (a, b) = (at(x as usize, y as usize), at(x as usize + 1, y as usize + 1));
                match (land(x - 1, y).is_some(), land(x + 1, y).is_some()) {
                    (true, false) => m.poly(&[(a.x, a.y), (b.x, a.y), (a.x, b.y)], s),
                    (false, true) => m.poly(&[(a.x, a.y), (b.x, a.y), (b.x, b.y)], s),
                    _ => m,
                };
            }
        }
    }
    // Liquids: one pool for everything that hangs together, as long as it fills all of its basin.
    let mut wet = only(&|t| matches!(t, Tile::Wet(_)));
    for i in 0..wet.len() {
        let k = wet[i];
        if k == 0 {
            continue;
        }
        let (mut todo, mut mine) = (vec![i], vec![]);
        wet[i] = 0;
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        while let Some(j) = todo.pop() {
            mine.push(j);
            let (x, y) = (j % w, j / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            let mut look = |j: usize| {
                if wet[j] == k {
                    wet[j] = 0;
                    todo.push(j);
                }
            };
            if x > 0 {
                look(j - 1);
            }
            if x + 1 < w {
                look(j + 1);
            }
            if y > 0 {
                look(j - w);
            }
            if y + 1 < h {
                look(j + w);
            }
        }
        let Tile::Wet(liquid) = d.tiles[k as usize - 1] else { continue };
        let whole = (y0..y1).all(|y| (x0..x1).all(|x| d.cells[y * w + x] == k || land(x as i32, y as i32).is_some()));
        if whole {
            let (a, b) = (at(x0, y0), at(x1, y1));
            m.pools.push(Pool { x0: a.x, x1: b.x, top: a.y + RIM, bottom: b.y, k: liquid });
            continue;
        }
        let mut cells = vec![0u16; w * h];
        mine.iter().for_each(|&j| cells[j] = 1);
        for (_, x0, y0, x1, y1) in boxes(&cells, w, h) {
            let (a, b) = (at(x0, y0), at(x1, y1));
            let open = (x0..x1).any(|x| y0 == 0 || cells[(y0 - 1) * w + x] == 0);
            m.pools.push(Pool { x0: a.x, x1: b.x, top: a.y + if open { RIM } else { 0.0 }, bottom: b.y, k: liquid });
        }
    }
    for y in 0..h {
        for x in 0..w {
            let Some(t) = of(x as i32, y as i32) else { continue };
            let mid = at(x, y) + v2(n, n) * 0.5;
            let foot = mid + v2(0.0, n * 0.5);
            match *t {
                Tile::Start => *start = Some(foot - v2(0.0, 90.0f32.min(foot.y - 8.0))),
                Tile::Thing(key, flip, fixed) => m.props.push(Prop { key, p: foot, flip, fixed }),
                Tile::Decor(k) => decorate(m, k, foot, false),
                Tile::Lamp(r, c, beat) => {
                    m.set.draw(mid.x as i32, mid.y as i32 + 7, || decor::bulkhead(true));
                    m.lamps.push(Lamp { p: mid, r, c, beat });
                }
                _ => {}
            }
        }
    }
}
