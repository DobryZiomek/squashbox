//! Everything that can be spawned: names, categories, behaviour and the numbers behind it.

use crate::art::{folk, plants, props, props2};
use crate::audio::Sfx;
use crate::gfx::pix::Sprite;
use crate::math::*;
use super::events::Rule;
use super::liquid::{self, Liquid};
use super::plant;
use std::collections::HashMap;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cat {
    Folk,
    Blades,
    Guns,
    Booms,
    Machines,
    Signals,
    Potions,
    Liquids,
    Seeds,
    Blocks,
    Things,
    /// From the player's own mods.
    Mods,
    /// Parts of other items and projectiles. Not in the menu.
    Hidden,
}

impl Cat {
    pub const SHOWN: [Cat; 12] = [Cat::Folk, Cat::Blades, Cat::Guns, Cat::Booms, Cat::Machines, Cat::Signals, Cat::Potions, Cat::Liquids, Cat::Seeds, Cat::Blocks, Cat::Things, Cat::Mods];
    pub fn name(self) -> &'static str {
        match self {
            Cat::Folk => "Patchfolk",
            Cat::Blades => "Blades & bats",
            Cat::Guns => "Guns",
            Cat::Booms => "Booms",
            Cat::Machines => "Machines",
            Cat::Signals => "Signals",
            Cat::Potions => "Potions",
            Cat::Liquids => "Liquids",
            Cat::Seeds => "Seeds",
            Cat::Blocks => "Blocks",
            Cat::Things => "Things",
            Cat::Mods => "Mods",
            Cat::Hidden => "",
        }
    }
    /// Item whose picture stands for the whole category.
    pub fn icon(self) -> &'static str {
        match self {
            Cat::Folk => "pumpkin",
            Cat::Blades => "hatchet",
            Cat::Guns => "revolver",
            Cat::Booms => "dynamite",
            Cat::Machines => "saw",
            Cat::Signals => "bulb",
            Cat::Potions => "shot_graft",
            Cat::Liquids => "liq_water",
            Cat::Seeds => "seed_sunflower",
            Cat::Blocks => "smallcrate",
            Cat::Things => "duck",
            Cat::Mods | Cat::Hidden => "",
        }
    }
}

/// Things that flow, drip or get injected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brew {
    Juice,
    Water,
    Fuel,
    Zest,
    Acid,
    Frost,
    Fizz,
    Graft,
    Nap,
    /// Wet, but that's all.
    Plain,
    Milk,
    Slime,
    Glue,
    Toxic,
    Lava,
    Cement,
    Nitro,
    Honey,
    Mercury,
    /// Hard as steel for a while.
    Steel,
    /// Takes the weight off.
    Float,
}

impl Brew {
    pub fn color(self) -> u32 {
        match self {
            Brew::Juice => 0xf08a1f,
            Brew::Water => 0x6fb4e8,
            Brew::Fuel => 0xd8b04a,
            Brew::Zest => 0xffe03a,
            Brew::Acid => 0x8aff3a,
            Brew::Frost => 0x9ae6ff,
            Brew::Fizz => 0xff7ad0,
            Brew::Graft => 0x4fd08a,
            Brew::Nap => 0x9a7af0,
            Brew::Plain => 0x9aa4b8,
            Brew::Milk => 0xf0e8d8,
            Brew::Slime => 0x62c83e,
            Brew::Glue => 0xf2e2b0,
            Brew::Toxic => 0x9ed622,
            Brew::Lava => 0xff7a1e,
            Brew::Cement => 0x9a979c,
            Brew::Nitro => 0xeedc86,
            Brew::Honey => 0xe0941c,
            Brew::Mercury => 0xb4bccb,
            Brew::Steel => 0xa9b4cc,
            Brew::Float => 0xe6d6ff,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ammo {
    Bullet,
    Nail,
    Bolt,
    Rocket,
    Flame,
    Arc,
    Beam,
    Frost,
    /// Throws an item of its own. Bombs come out lit.
    Throw(&'static str),
    /// A jet of whatever is in the tank.
    Stream,
    /// Through everything but the ground, after a moment of charging.
    Rail,
    /// A bolt that stays tied to the gun.
    Harpoon,
    /// Nothing but air.
    Puff,
}

#[derive(Clone, Copy, Debug)]
pub struct Gun {
    pub ammo: Ammo,
    /// Seconds between shots; held triggers repeat only when `auto`.
    pub wait: f32,
    pub auto: bool,
    pub count: u32,
    /// Half-angle in radians.
    pub spread: f32,
    pub speed: f32,
    /// How many pixels it can chew through, weighted by hardness.
    pub energy: f32,
    /// Knock-back given to the target, and to the gun.
    pub push: f32,
    pub kick: f32,
    pub sfx: Sfx,
    /// In sprite pixels, facing right.
    pub muzzle: (f32, f32),
    /// Sideways cartridge ejection.
    pub case: bool,
    /// Shots for one pull.
    pub burst: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blast {
    Fire,
    Cold,
    Pull,
    Sparkle,
    Doom,
    /// Splashes a liquid around.
    Splash(u16),
    /// Switches machines off for a while.
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bomb {
    pub kind: Blast,
    /// Seconds from activation to the bang.
    pub fuse: f32,
    pub radius: f32,
    pub power: f32,
    /// Impact that sets it off by itself.
    pub touchy: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Act {
    Plain,
    Folk(usize),
    Gun(Gun),
    Bomb(Bomb),
    Mine,
    Chainsaw,
    Motor,
    Piston,
    Conveyor,
    Blower,
    Thruster,
    Saw,
    Magnet,
    Spring,
    Plate(f32),
    Press,
    Blender,
    Gyro,
    Balloon,
    Battery,
    Button,
    Lever,
    Lamp,
    Lantern,
    Siren,
    Coil,
    Ticker,
    Eye,
    Pad,
    Not,
    And,
    Latch,
    Inject(Brew),
    Pour(Brew),
    WaterBomb,
    Torch,
    Lighter,
    Bandage,
    Truck,
    Cart,
    Deck,
    Duck,
    Horn,
    Bell,
    /// Number in the book of liquids. Not a thing: it gets poured.
    Liquid(u16),
    /// Grows once it lies on something. Number in [`plant::KINDS`].
    Seed(u8),
    /// A limb of such a plant.
    Plant(u8),
    /// Bores into whatever its tip touches.
    Drill,
    /// Gives whatever its tip touches a jolt.
    Zapper,
    /// Its end gets red-hot.
    Brand,
    /// Turns around in the air and comes back.
    Boomerang,
    /// Points the gun on top of it at patchfolk.
    Turret,
    /// Thin glass with this liquid in it.
    Flask(u16),
    Smoke,
    Gas,
    Flare,
    /// Lets this liquid run.
    Tap(u16),
    Drain,
    Pump,
    Sprinkler(u16),
    Servo,
    Winch,
    Rotor,
    Shredder,
    Hover,
    Teleport,
    HeatLamp,
    Vacuum,
    Levitator,
    Or,
    Xor,
    Delay,
    Pulse,
    Radio,
    Keys,
    HeatEye,
    Float,
    Dynamo,
    Chime,
    Hatch,
    Umbrella,
    Piano,
    /// Nothing but the rules a mod gave it.
    Smart { knob: Knob, wire: Wire },
}

/// What a thing with rules does with the wires on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wire {
    /// One can't put any on it.
    No,
    /// A signal switches it on for as long as it lasts, and goes on to whatever comes next.
    Passes,
    /// Its rules decide what a signal does. Others hear whether it is on.
    State,
    /// Its rules decide what others hear as well.
    Sends,
}

/// How something that only has rules is worked by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    None,
    /// "Use" sets off a rule.
    Push,
    /// "Use" and signals switch it on and off.
    Switch,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub key: &'static str,
    pub name: &'static str,
    pub cat: Cat,
    pub desc: &'static str,
    pub act: Act,
    /// Everything that isn't built in, because a mod brought it along.
    pub extra: Option<&'static Extra>,
}

impl Item {
    /// Key of the item whose ways this one has: its own, unless a mod copied another.
    pub fn kin(&self) -> &'static str {
        self.extra.filter(|e| !e.kin.is_empty()).map_or(self.key, |e| e.kin)
    }
    /// How much larger than that item's picture its own one is. Spouts, axles and the like move along.
    pub fn fit(&self) -> (f32, f32) {
        self.extra.map_or((1.0, 1.0), |e| e.fit)
    }
    pub fn rules(&self) -> &'static [Rule] {
        self.extra.map_or(&[], |e| &e.rules)
    }
    /// Where one can see what is in it.
    pub fn window(&self) -> Option<(i32, i32, i32, i32)> {
        self.extra.map_or_else(|| props2::window_of(self.key), |e| e.window)
    }
    /// The liquid it usually comes with.
    pub fn holds(&self) -> Option<u16> {
        self.extra.and_then(|e| e.fill).or_else(|| self.act.holds())
    }
    /// Can it be filled with any liquid?
    pub fn refills(&self) -> bool {
        props2::window_of(self.kin()).is_some()
    }
}

/// What a mod says about an item of its own.
#[derive(Clone, Debug)]
pub struct Extra {
    /// Name of the mod.
    pub from: &'static str,
    /// Key of the item it is like, empty if there is none.
    pub kin: &'static str,
    /// See [`Item::fit`]. Points of its own are stored so that they come out right all the same.
    pub fit: (f32, f32),
    pub pic: Arc<Sprite>,
    pub blade: Option<Blade>,
    pub grip: Option<(f32, f32, bool)>,
    pub window: Option<(i32, i32, i32, i32)>,
    /// What is in its tank.
    pub fill: Option<u16>,
    /// Multiplies the weight of the pixels.
    pub heft: f32,
    pub proof: bool,
    /// Keeps water out, like a boat.
    pub hull: bool,
    /// Friction and bounciness, instead of the material's.
    pub fric: Option<f32>,
    pub rest: Option<f32>,
    pub light: Option<Glow>,
    /// What comes attached to it. With wheels of its own it does without those of the item it is like.
    pub parts: Vec<Joined>,
    pub wheels: bool,
    pub rules: Vec<Rule>,
    /// Names of the numbers in its rules.
    pub nums: Vec<&'static str>,
    /// Do its rules care about what touches it?
    pub feels: bool,
}

impl Extra {
    /// Nothing special at all, except where it is from.
    pub fn plain(from: &'static str) -> Extra {
        Extra {
            from,
            kin: "",
            fit: (1.0, 1.0),
            pic: Arc::default(),
            blade: None,
            grip: None,
            window: None,
            fill: None,
            heft: 1.0,
            proof: false,
            hull: false,
            fric: None,
            rest: None,
            light: None,
            parts: vec![],
            wheels: false,
            rules: vec![],
            nums: vec![],
            feels: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub r: f32,
    pub c: [f32; 3],
    /// Shines even when it is switched off.
    pub always: bool,
}

/// Another item that comes along with one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joined {
    pub key: &'static str,
    /// Where on the main thing, in pixels of its picture.
    pub at: (f32, f32),
    /// Which of its own points goes there. For ropes and springs: where on the picture of the main
    /// thing they end.
    pub by: Option<(f32, f32)>,
    pub how: Fix,
    /// Drawn behind it.
    pub behind: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    Weld,
    Hinge,
    /// On a sprung axle, driven by an engine if there is one.
    Wheel,
    Rope,
    Spring,
}

/// A kind of folk in the book.
pub struct Kin {
    pub sp: &'static folk::Species,
    /// A picture with all its parts on it, instead of the painted ones.
    pub sheet: Option<Arc<Sprite>>,
}

impl Kin {
    pub fn doll(&self) -> folk::Doll {
        let mut d = folk::doll(self.sp);
        if let Some(sheet) = &self.sheet {
            folk::repaint(&mut d, sheet);
        }
        d
    }
}

/// What mods bring along.
#[derive(Default)]
pub struct Pack {
    /// One with the key of an item the game already has takes its place.
    pub items: Vec<Item>,
    pub liquids: Vec<Liquid>,
    pub folk: Vec<Kin>,
}

const fn it(cat: Cat, key: &'static str, name: &'static str, desc: &'static str, act: Act) -> Item {
    Item { key, name, cat, desc, act, extra: None }
}

#[allow(clippy::too_many_arguments)]
const fn gun(ammo: Ammo, wait: f32, auto: bool, count: u32, spread: f32, speed: f32, energy: f32, push: f32, kick: f32, sfx: Sfx, muzzle: (f32, f32), case: bool) -> Act {
    Act::Gun(Gun { ammo, wait, auto, count, spread, speed, energy, push, kick, sfx, muzzle, case, burst: 1 })
}
/// The same gun, firing several shots for one pull.
const fn burst(n: u8, a: Act) -> Act {
    match a {
        Act::Gun(g) => Act::Gun(Gun { burst: n, ..g }),
        _ => a,
    }
}
impl Act {
    /// The liquid that comes in it or out of it, unless the player picks another.
    pub fn holds(&self) -> Option<u16> {
        match self {
            Act::Flask(k) | Act::Tap(k) | Act::Sprinkler(k) => Some(*k),
            Act::Gun(g) if g.ammo == Ammo::Stream => Some(0),
            _ => None,
        }
    }
}

const fn bomb(kind: Blast, fuse: f32, radius: f32, power: f32, touchy: f32) -> Act {
    Act::Bomb(Bomb { kind, fuse, radius, power, touchy })
}

use Act::*;
use Cat::*;

const LIQ: &[Liquid] = liquid::BASE;

/// What the game itself brings along.
static BASE: &[Item] = &[
    it(Cat::Folk, "pumpkin", folk::SPECIES[0].name, folk::SPECIES[0].desc, Act::Folk(0)),
    it(Cat::Folk, "butternut", folk::SPECIES[1].name, folk::SPECIES[1].desc, Act::Folk(1)),
    it(Cat::Folk, "melon", folk::SPECIES[2].name, folk::SPECIES[2].desc, Act::Folk(2)),
    it(Cat::Folk, "cuke", folk::SPECIES[3].name, folk::SPECIES[3].desc, Act::Folk(3)),
    it(Cat::Folk, "luffa", folk::SPECIES[4].name, folk::SPECIES[4].desc, Act::Folk(4)),
    it(Cat::Folk, "calabash", folk::SPECIES[5].name, folk::SPECIES[5].desc, Act::Folk(5)),
    it(Cat::Folk, "dummy", folk::SPECIES[6].name, folk::SPECIES[6].desc, Act::Folk(6)),
    //
    it(Blades, "knife", "Carving Knife", "The one tool every pumpkin fears. Stabs and slices.", Plain),
    it(Blades, "machete", "Machete", "Swing it fast and limbs come off.", Plain),
    it(Blades, "sickle", "Sickle", "A curved harvesting blade.", Plain),
    it(Blades, "scythe", "Scythe", "Reaps what you sow. All of it, at once.", Plain),
    it(Blades, "hatchet", "Hatchet", "Splits logs, crates and disagreements.", Plain),
    it(Blades, "pitchfork", "Pitchfork", "Four points, all of them sharp.", Plain),
    it(Blades, "stake", "Bean Stake", "A long pointy pole. Skewers several folk in a row.", Plain),
    it(Blades, "rake", "Rake", "Leave it lying around. You know what happens.", Plain),
    it(Blades, "shovel", "Shovel", "Whacks, stabs, and has a decent edge.", Plain),
    it(Blades, "mallet", "Mallet", "Wooden and friendly. Relatively.", Plain),
    it(Blades, "sledge", "Sledgehammer", "Very heavy at one end.", Plain),
    it(Blades, "bat", "Bat", "Light, quick and satisfying.", Plain),
    it(Blades, "pan", "Frying Pan", "Cast iron. Stops small bullets, starts arguments.", Plain),
    it(Blades, "chainsaw", "Chainsaw", "Activate to start the chain. Chews through nearly anything soft.", Chainsaw),
    it(Blades, "cleaver", "Cleaver", "Short, broad and heavy. One chop is usually enough.", Plain),
    it(Blades, "sabre", "Sabre", "Long, curved and very quick to draw juice.", Plain),
    it(Blades, "spear", "Spear", "Keeps folk at a distance, or on the end of it.", Plain),
    it(Blades, "battleaxe", "Battle Axe", "Two edges, so there is no wrong way round.", Plain),
    it(Blades, "pickaxe", "Pickaxe", "Cracks stone that a sledgehammer only tickles.", Plain),
    it(Blades, "crowbar", "Crowbar", "Whatever it hits comes loose: welds, hinges, ropes and glue.", Plain),
    it(Blades, "wrench", "Wrench", "Switches machines on and off by hitting them.", Plain),
    it(Blades, "rollingpin", "Rolling Pin", "Flour not included.", Plain),
    it(Blades, "spikebat", "Spiked Bat", "A bat with a point to make. Leaves leaks.", Plain),
    it(Blades, "flail", "Flail", "A spiked ball on a chain. Swing it, then duck.", Plain),
    it(Blades, "star", "Throwing Star", "Throw it any way you like, it lands point first.", Plain),
    it(Blades, "boomerang", "Boomerang", "Throw it hard and it turns around and comes back.", Boomerang),
    it(Blades, "drill", "Power Drill", "Switch it on and lean in. Goes through stone and steel.", Drill),
    it(Blades, "zapstick", "Zap Stick", "Switched on, it gives whatever its tip touches a nasty jolt.", Zapper),
    it(Blades, "brand", "Branding Iron", "Switch it on and give it a moment to glow. Leaves a mark.", Brand),
    //
    it(Guns, "pistol", "Pistol", "Small, simple, does the job.", gun(Ammo::Bullet, 0.14, false, 1, 0.012, 2900.0, 170.0, 520.0, 260.0, Sfx::Pistol, (16.0, 1.5), true)),
    it(Guns, "revolver", "Revolver", "Slow, heavy shots. Never seems to run out.", gun(Ammo::Bullet, 0.34, false, 1, 0.006, 3300.0, 360.0, 1300.0, 620.0, Sfx::Revolver, (21.0, 2.5), false)),
    it(Guns, "smg", "Pea Shooter", "Fires very fast and not very straight.", gun(Ammo::Bullet, 0.062, true, 1, 0.055, 2700.0, 120.0, 330.0, 170.0, Sfx::Smg, (24.0, 3.0), true)),
    it(Guns, "shotgun", "Double Barrel", "Nine pellets a pull. Best served close.", gun(Ammo::Bullet, 0.62, false, 9, 0.095, 2600.0, 105.0, 420.0, 1900.0, Sfx::Shotgun, (42.0, 2.5), true)),
    it(Guns, "rifle", "Crow Rifle", "Long, precise, goes through three folk and a crate.", gun(Ammo::Bullet, 0.85, false, 1, 0.001, 4600.0, 980.0, 2300.0, 1500.0, Sfx::Rifle, (56.0, 4.5), true)),
    it(Guns, "harvester", "Harvester", "Automatic rifle for bulk picking.", gun(Ammo::Bullet, 0.095, true, 1, 0.022, 3500.0, 300.0, 700.0, 380.0, Sfx::Harvester, (48.0, 4.5), true)),
    it(Guns, "thresher", "Thresher", "Four barrels and no patience. Hold on tight.", gun(Ammo::Bullet, 0.034, true, 1, 0.045, 3300.0, 230.0, 520.0, 240.0, Sfx::Thresher, (54.0, 10.0), true)),
    it(Guns, "nailer", "Nail Gun", "Nails things to whatever is behind them.", gun(Ammo::Nail, 0.16, true, 1, 0.01, 2300.0, 210.0, 260.0, 120.0, Sfx::Nail, (17.0, 2.5), false)),
    it(Guns, "crossbow", "Crossbow", "Quiet. Pins folk to the scenery.", gun(Ammo::Bolt, 0.7, false, 1, 0.003, 1500.0, 0.0, 0.0, 420.0, Sfx::Bow, (38.0, 7.5), false)),
    it(Guns, "burner", "Weed Burner", "Sprays burning fuel. Also good for relighting friends.", gun(Ammo::Flame, 0.02, true, 1, 0.11, 460.0, 0.0, 0.0, 14.0, Sfx::Flame, (47.0, 8.5), false)),
    it(Guns, "cob", "Cob Launcher", "Fires exploding sweetcorn.", gun(Ammo::Rocket, 0.95, false, 1, 0.006, 620.0, 0.0, 0.0, 700.0, Sfx::Cob, (51.0, 5.0), false)),
    it(Guns, "eel", "Eel Gun", "Throws lightning. Jumps between anything that conducts.", gun(Ammo::Arc, 0.24, true, 1, 0.0, 0.0, 0.0, 0.0, 90.0, Sfx::Arc, (41.0, 6.5), false)),
    it(Guns, "sunbeam", "Sunbeam", "A steady cutting ray. Metal reflects it.", gun(Ammo::Beam, 0.016, true, 1, 0.0, 0.0, 0.0, 0.0, 0.0, Sfx::Ray, (42.0, 5.5), false)),
    it(Guns, "frostbiter", "Frostbiter", "Freezes things until they shatter.", gun(Ammo::Frost, 0.02, true, 1, 0.13, 420.0, 0.0, 0.0, 10.0, Sfx::Frost, (38.0, 6.5), false)),
    it(Guns, "pocket", "Pocket Pistol", "Tiny. Most of the noise is embarrassment.", gun(Ammo::Bullet, 0.12, false, 1, 0.03, 2500.0, 110.0, 340.0, 150.0, Sfx::Pistol, (12.0, 2.5), true)),
    it(Guns, "handcannon", "Hand Cannon", "A pistol for people with strong wrists.", gun(Ammo::Bullet, 0.5, false, 1, 0.008, 3600.0, 620.0, 2200.0, 1300.0, Sfx::Revolver, (30.0, 2.5), true)),
    it(Guns, "autopistol", "Auto Pistol", "Empties itself in the general direction of things.", gun(Ammo::Bullet, 0.045, true, 1, 0.08, 2600.0, 105.0, 280.0, 190.0, Sfx::Smg, (20.0, 1.5), true)),
    it(Guns, "chopper", "Bean Chopper", "A drum full of beans, all in a hurry.", gun(Ammo::Bullet, 0.075, true, 1, 0.035, 2900.0, 190.0, 430.0, 230.0, Sfx::Harvester, (48.0, 5.5), true)),
    it(Guns, "burst", "Three-Pea Rifle", "Three peas for every pull.", burst(3, gun(Ammo::Bullet, 0.34, false, 1, 0.012, 3600.0, 280.0, 620.0, 330.0, Sfx::Harvester, (50.0, 6.0), true))),
    it(Guns, "musket", "Musket", "One big ball, a cloud of smoke, and plenty of time to think.", gun(Ammo::Bullet, 1.6, false, 1, 0.014, 2700.0, 560.0, 2600.0, 1700.0, Sfx::Musket, (76.0, 3.5), false)),
    it(Guns, "sawnoff", "Sawn-Off", "Twelve pellets that can't agree where to go.", gun(Ammo::Bullet, 0.55, false, 12, 0.2, 2300.0, 95.0, 380.0, 2100.0, Sfx::Shotgun, (30.0, 3.0), true)),
    it(Guns, "combine", "Combine", "A shotgun that doesn't stop. Clears a whole field.", gun(Ammo::Bullet, 0.17, true, 7, 0.085, 2600.0, 95.0, 330.0, 900.0, Sfx::Shotgun, (52.0, 4.5), true)),
    it(Guns, "bigcrow", "Big Crow", "Long as a fence and twice as rude. Goes through a truck.", gun(Ammo::Bullet, 1.3, false, 1, 0.0005, 5600.0, 10_500.0, 7000.0, 3800.0, Sfx::Rifle, (94.0, 9.0), true)),
    it(Guns, "railgun", "Rail Gun", "Takes a moment to charge. Then it goes through everything but the ground.", gun(Ammo::Rail, 0.9, false, 1, 0.0, 200_000.0, 60_000.0, 5000.0, 2600.0, Sfx::Rail, (71.0, 8.0), false)),
    it(Guns, "slingshot", "Slingshot", "Fires pebbles. Breaks windows, annoys folk.", gun(Ammo::Throw("pebble"), 0.35, false, 1, 0.01, 950.0, 0.0, 0.0, 30.0, Sfx::Sling, (15.0, 2.0), false)),
    it(Guns, "popper", "Popcorn Gun", "Fires hot popcorn. Harmless, and it gets everywhere.", gun(Ammo::Throw("popcorn"), 0.05, true, 1, 0.16, 520.0, 0.0, 0.0, 12.0, Sfx::Pop, (50.0, 14.0), false)),
    it(Guns, "pinelauncher", "Pinecone Launcher", "Lobs lit pinecones over walls.", gun(Ammo::Throw("pinecone"), 0.6, false, 1, 0.01, 640.0, 0.0, 0.0, 620.0, Sfx::Cob, (50.0, 7.5), false)),
    it(Guns, "flaregun", "Flare Gun", "Fires a red light that sticks, burns, and shows the way.", gun(Ammo::Throw("flareshell"), 0.8, false, 1, 0.01, 720.0, 0.0, 0.0, 260.0, Sfx::Cob, (20.0, 2.5), false)),
    it(Guns, "harpoon", "Harpoon Gun", "A barbed bolt on a rope. Shoot, then pull.", gun(Ammo::Harpoon, 1.0, false, 1, 0.0, 1350.0, 0.0, 0.0, 520.0, Sfx::Bow, (61.0, 6.0), false)),
    it(Guns, "soaker", "Soaker", "Squirts any liquid. Pick one in its menu.", gun(Ammo::Stream, 0.016, true, 1, 0.03, 0.0, 0.0, 0.0, 6.0, Sfx::Pour, (50.0, 10.0), false)),
    it(Guns, "aircannon", "Air Cannon", "One big puff. Knocks everything over and breaks nothing.", gun(Ammo::Puff, 0.7, false, 1, 0.0, 0.0, 0.0, 0.0, 700.0, Sfx::Puff, (50.0, 10.0), false)),
    it(Guns, "cannon", "Field Cannon", "Rolls on its wheel, kicks like a mule, fires iron balls.", gun(Ammo::Throw("cannonball"), 1.4, false, 1, 0.004, 1500.0, 0.0, 0.0, 26_000.0, Sfx::Cannon, (88.0, 9.0), false)),
    it(Guns, "turret", "Turret", "Switch it on and it shoots at every patchfolk it can see.", Turret),
    //
    it(Booms, "pinecone", "Pinecone", "Three-second fuse. Throw it, don't hold it.", bomb(Blast::Fire, 3.0, 135.0, 330.0, 30.0)),
    it(Booms, "dynamite", "Dynamite", "Old-fashioned and very loud.", bomb(Blast::Fire, 4.0, 210.0, 520.0, 38.0)),
    it(Booms, "keg", "Powder Keg", "Hates fire, bullets and being dropped.", bomb(Blast::Fire, 1.2, 250.0, 620.0, 20.0)),
    it(Booms, "drum", "Fuel Drum", "Bursts into a big ball of flames.", bomb(Blast::Fire, 0.6, 220.0, 420.0, 24.0)),
    it(Booms, "mine", "Garden Mine", "Activate to arm it, then stay off the lawn.", Mine),
    it(Booms, "putty", "Blast Putty", "Sticks to things. Set it off by hand or by wire.", bomb(Blast::Fire, 0.05, 165.0, 460.0, 60.0)),
    it(Booms, "firework", "Firework", "Up it goes, and then it goes off.", bomb(Blast::Sparkle, 1.5, 100.0, 170.0, 45.0)),
    it(Booms, "coldsnap", "Cold Snap", "Freezes everything nearby solid.", bomb(Blast::Cold, 2.0, 190.0, 120.0, 34.0)),
    it(Booms, "imploder", "Imploder", "Pulls the whole neighbourhood in. Then lets go.", bomb(Blast::Pull, 1.0, 330.0, 560.0, 30.0)),
    it(Booms, "turnip", "Prize Turnip", "Grew a little too well. Please stand several maps away.", bomb(Blast::Doom, 5.0, 900.0, 1500.0, 80.0)),
    it(Booms, "nitrobottle", "Nitro Bottle", "Nitroglycerine in thin glass. Put it down gently.", Flask(8)),
    it(Booms, "firebottle", "Fire Bottle", "Light it, throw it. Breaks into a burning puddle.", Flask(9)),
    it(Booms, "pomegranate", "Pomegranate", "Bursts into eight seeds, and then those burst.", bomb(Blast::Fire, 2.5, 90.0, 230.0, 34.0)),
    it(Booms, "sticky", "Burr Bomb", "Sticks to the first thing it touches. Two seconds once you press it.", bomb(Blast::Fire, 2.0, 140.0, 360.0, 60.0)),
    it(Booms, "gasbottle", "Gas Bottle", "Shoot a hole in it and it takes off. Set fire to it and it blows up.", Gas),
    it(Booms, "smokepot", "Smoke Pot", "Fifteen seconds of thick smoke. Turrets can't see through it.", Smoke),
    it(Booms, "blackout", "Blackout", "Every machine nearby goes dead for ten seconds.", bomb(Blast::Dark, 1.5, 420.0, 0.0, 60.0)),
    it(Booms, "lavabomb", "Lava Bomb", "Cracks open and splashes lava about.", bomb(Blast::Splash(6), 1.8, 90.0, 260.0, 34.0)),
    it(Booms, "gluebomb", "Glue Bomb", "Splashes glue over everything. Nobody goes anywhere.", bomb(Blast::Splash(4), 1.8, 90.0, 220.0, 34.0)),
    //
    it(Machines, "motor", "Motor Wheel", "Spins when switched on. Weld or hinge things to it.", Motor),
    it(Machines, "piston", "Piston", "Pushes its head out, then pulls it back in.", Piston),
    it(Machines, "conveyor", "Conveyor", "Carries things along. Activate to switch on, flip to reverse.", Conveyor),
    it(Machines, "blower", "Blower", "Blows a strong wind out of the front.", Blower),
    it(Machines, "thruster", "Thruster", "Strap it to something and light it.", Thruster),
    it(Machines, "saw", "Buzz Saw", "A spinning blade with no safety features.", Saw),
    it(Machines, "magnet", "Magnet", "Drags metal towards its poles.", Magnet),
    it(Machines, "springpad", "Spring Pad", "Launches whatever lands on it.", Spring),
    it(Machines, "hotplate", "Hot Plate", "Gets hot enough to fry on.", Plate(520.0)),
    it(Machines, "coldplate", "Cold Plate", "Gets cold enough to snap things.", Plate(-140.0)),
    it(Machines, "press", "Juice Press", "Squeezes until nothing is left to squeeze.", Press),
    it(Machines, "blender", "Blender", "Family size. Lid not included.", Blender),
    it(Machines, "gyro", "Gyro", "Keeps whatever it is attached to upright.", Gyro),
    it(Machines, "balloon", "Balloon", "Floats up. Tie something to it.", Balloon),
    it(Machines, "tap", "Tap", "Runs with any liquid you pick in its menu.", Tap(0)),
    it(Machines, "pump", "Pump", "Sucks liquid in at the back and pushes it out in front.", Pump),
    it(Machines, "drain", "Drain", "Swallows every liquid that reaches it.", Drain),
    it(Machines, "sprinkler", "Sprinkler", "Rains on everything around it. Water, unless you pick something else.", Sprinkler(0)),
    it(Machines, "mixer", "Cement Mixer", "Pours wet cement. It hardens after a while, so be quick.", Tap(7)),
    it(Machines, "servo", "Servo Arm", "Swings its arm a quarter turn while it is on, and back again.", Servo),
    it(Machines, "winch", "Winch", "Reels in every rope tied to it. Flip it to let them out.", Winch),
    it(Machines, "rotor", "Rotor", "Lifts whatever you build under it. Mind the blades.", Rotor),
    it(Machines, "hoverpad", "Hover Pad", "Floats a little above the ground and carries a good load.", Hover),
    it(Machines, "levitator", "Levitator", "Its beam gently lifts whatever is above it.", Levitator),
    it(Machines, "vacuum", "Vacuum", "Sucks everything in and swallows what fits, liquids too.", Vacuum),
    it(Machines, "heatlamp", "Heat Lamp", "Warms whatever it shines on until it melts, boils or burns.", HeatLamp),
    it(Machines, "teleporter", "Teleporter", "Put down two. What rests on one turns up on the next.", Teleport),
    it(Machines, "shredder", "Shredder", "What falls in comes out as confetti.", Shredder),
    //
    it(Signals, "battery", "Battery", "Always on. Wire it to a machine to power it.", Battery),
    it(Signals, "button", "Button", "Sends a signal while something presses it.", Button),
    it(Signals, "lever", "Lever", "Stays on or off until you flip it.", Lever),
    it(Signals, "plate", "Pressure Plate", "Sends a signal while something stands on it.", Pad),
    it(Signals, "eye", "Tripwire Eye", "Sends a signal while its beam is broken.", Eye),
    it(Signals, "ticker", "Ticker", "Switches on and off again, forever.", Ticker),
    it(Signals, "gate_not", "NOT Gate", "Flips the signal it gets.", Not),
    it(Signals, "gate_and", "AND Gate", "On only while every wire into it is on.", And),
    it(Signals, "latch", "Latch", "Each pulse flips it over. Remembers.", Latch),
    it(Signals, "gate_or", "OR Gate", "On while at least one wire into it is on.", Or),
    it(Signals, "gate_xor", "XOR Gate", "On while exactly one of two wires into it is on.", Xor),
    it(Signals, "delay", "Delay", "Passes a signal on a little later. The slider says how much.", Delay),
    it(Signals, "pulse", "Pulse", "Turns any signal into one short blip.", Pulse),
    it(Signals, "radio", "Radio", "No wires in between: what goes into one comes out of all others on its channel.", Radio),
    it(Signals, "keys", "Key Switch", "On while you hold its key. The slider picks J, K, L, U, I or O.", Keys),
    it(Signals, "heateye", "Heat Eye", "On while it sees fire or something hot.", HeatEye),
    it(Signals, "float", "Float Switch", "Floats. On while it sits in water or any other liquid.", Act::Float),
    it(Signals, "dynamo", "Dynamo", "On while it turns. Put it on a wheel.", Dynamo),
    it(Signals, "chime", "Chime", "Plays a note for every signal. The slider picks which one.", Chime),
    it(Signals, "bulb", "Light Bulb", "Lights up. Breaks easily.", Lamp),
    it(Signals, "lantern", "Lantern", "Warm light. Water puts it out, and so does a good kick.", Lantern),
    it(Signals, "siren", "Siren", "Loud and red.", Siren),
    it(Signals, "coil", "Zap Coil", "Throws lightning at the nearest thing that conducts.", Coil),
    //
    it(Potions, "shot_juice", "Juice Syringe", "Tops up lost juice.", Inject(Brew::Juice)),
    it(Potions, "shot_zest", "Zest Syringe", "Pure pep. Wakes folk up and relights a snuffed wick.", Inject(Brew::Zest)),
    it(Potions, "shot_graft", "Graft Syringe", "Closes wounds and regrows rind.", Inject(Brew::Graft)),
    it(Potions, "shot_nap", "Nap Syringe", "Goodnight.", Inject(Brew::Nap)),
    it(Potions, "shot_acid", "Acid Syringe", "Dissolves from the inside.", Inject(Brew::Acid)),
    it(Potions, "shot_frost", "Frost Syringe", "Freezes from the inside.", Inject(Brew::Frost)),
    it(Potions, "shot_fizz", "Fizz Syringe", "Builds up pressure. Then a pop.", Inject(Brew::Fizz)),
    it(Potions, "shot_steel", "Steel Syringe", "Rind as hard as steel, for half a minute.", Inject(Brew::Steel)),
    it(Potions, "shot_float", "Float Syringe", "Takes the weight off whatever it pricks. All of it.", Inject(Brew::Float)),
    it(Potions, "jar", "Jar", "Holds any liquid you pick in its menu, until it breaks.", Flask(2)),
    it(Potions, "wateringcan", "Watering Can", "Waters plants. Puts out fires, and glowing heads.", Pour(Brew::Water)),
    it(Potions, "fuelcan", "Fuel Can", "Pours lamp oil. Everything it touches burns better.", Pour(Brew::Fuel)),
    it(Potions, "waterbomb", "Water Balloon", "Splash.", WaterBomb),
    it(Potions, "torch", "Torch", "Sets things alight and relights wicks.", Torch),
    it(Potions, "lighter", "Lighter", "A small flame that fits in a hand.", Lighter),
    it(Potions, "bandage", "Bandage", "Touch it to a wound to stop the leak.", Bandage),
    //
    it(Liquids, "liq_water", "Water", LIQ[0].desc, Act::Liquid(0)),
    it(Liquids, "liq_milk", "Milk", LIQ[1].desc, Act::Liquid(1)),
    it(Liquids, "liq_juice", "Juice", LIQ[2].desc, Act::Liquid(2)),
    it(Liquids, "liq_slime", "Slime", LIQ[3].desc, Act::Liquid(3)),
    it(Liquids, "liq_glue", "Glue", LIQ[4].desc, Act::Liquid(4)),
    it(Liquids, "liq_toxic", "Toxic Waste", LIQ[5].desc, Act::Liquid(5)),
    it(Liquids, "liq_lava", "Lava", LIQ[6].desc, Act::Liquid(6)),
    it(Liquids, "liq_cement", "Cement", LIQ[7].desc, Act::Liquid(7)),
    it(Liquids, "liq_nitro", "Nitroglycerine", LIQ[8].desc, Act::Liquid(8)),
    it(Liquids, "liq_oil", "Lamp Oil", LIQ[9].desc, Act::Liquid(9)),
    it(Liquids, "liq_acid", "Acid", LIQ[10].desc, Act::Liquid(10)),
    it(Liquids, "liq_honey", "Honey", LIQ[11].desc, Act::Liquid(11)),
    it(Liquids, "liq_mercury", "Quicksilver", LIQ[12].desc, Act::Liquid(12)),
    it(Liquids, "liq_chill", "Liquid Cold", LIQ[13].desc, Act::Liquid(13)),
    //
    it(Seeds, "seed_pumpkin", "Pumpkin Seed", "Leave it on the ground. A vine grows, and somebody climbs down from it.", Act::Seed(0)),
    it(Seeds, "seed_butternut", "Butternut Seed", "A butternut in the making. Water makes it grow three times as fast.", Act::Seed(1)),
    it(Seeds, "seed_melon", "Melon Seed", "Spit it out and wait. Out comes a whole melon, legs and all.", Act::Seed(2)),
    it(Seeds, "seed_cuke", "Cucumber Seed", "Grows a cucumber. They are quick on their feet from day one.", Act::Seed(3)),
    it(Seeds, "seed_luffa", "Luffa Seed", "For people who grow their own sponges.", Act::Seed(4)),
    it(Seeds, "seed_calabash", "Calabash Seed", "Grows the hardest head in the garden.", Act::Seed(5)),
    it(Seeds, "seed_sunflower", "Sunflower Seed", "Tall, cheerful and completely harmless.", Act::Seed(6)),
    it(Seeds, "seed_bean", "Odd Bean", "Goes up. Keeps going up.", Act::Seed(7)),
    it(Seeds, "seed_oak", "Acorn", "A whole oak tree in there. Mind your head when you fell it.", Act::Seed(8)),
    it(Seeds, "seed_cactus", "Cactus Seed", "Pricks whoever leans on it. Pops balloons.", Act::Seed(9)),
    it(Seeds, "seed_snapper", "Snapper Seed", "Grows teeth. Bites any patchfolk within reach.", Act::Seed(10)),
    it(Seeds, "seed_boom", "Boom Seed", "A bush that bears live pinecones, and more once you pick them.", Act::Seed(11)),
    it(Seeds, "seed_glow", "Glowcap Spore", "Mushrooms that light up the dark.", Act::Seed(12)),
    //
    it(Blocks, "crate", "Crate", "It's a crate. It wouldn't be this sort of game without one.", Plain),
    it(Blocks, "smallcrate", "Small Crate", "Half the crate, twice the stacking.", Plain),
    it(Blocks, "plank", "Plank", "Bends? No. Snaps? Yes.", Plain),
    it(Blocks, "beam", "Wooden Beam", "Long and strong. Good for see-saws.", Plain),
    it(Blocks, "post", "Post", "An upright kind of plank.", Plain),
    it(Blocks, "log", "Log", "A good thick piece of tree. Floats, burns, squashes.", Plain),
    it(Blocks, "brick", "Brick", "Build with it or throw it.", Plain),
    it(Blocks, "cinder", "Cinder Block", "Heavier than it looks.", Plain),
    it(Blocks, "slab", "Concrete Slab", "A thick piece of floor.", Plain),
    it(Blocks, "sheet", "Metal Sheet", "Thin, but bullets bounce off.", Plain),
    it(Blocks, "girder", "Girder", "Red steel. Nothing here breaks it.", Plain),
    it(Blocks, "pane", "Glass Pane", "Try not to.", Plain),
    it(Blocks, "ice", "Ice Block", "Slippery, and melts near fire.", Plain),
    it(Blocks, "hay", "Hay Bale", "Soft landing, serious fire hazard.", Plain),
    it(Blocks, "sandbag", "Sandbag", "Swallows bullets.", Plain),
    it(Blocks, "mattress", "Mattress", "The softest thing here.", Plain),
    it(Blocks, "barrel", "Barrel", "Empty. Stacks well and floats even better.", Plain),
    it(Blocks, "box", "Cardboard Box", "Weighs nothing and burns at once.", Plain),
    it(Blocks, "anvil", "Anvil", "Best dropped from a height.", Plain),
    it(Blocks, "boulder", "Boulder", "Round, heavy, unstoppable.", Plain),
    it(Blocks, "wedge", "Ramp", "A big wedge of wood. Skateboards love it.", Plain),
    it(Blocks, "stairs", "Stairs", "Four steps up, or one long fall down.", Plain),
    it(Blocks, "hatch", "Sliding Door", "Slides open while it gets a signal. Stand it up or lay it down.", Hatch),
    it(Blocks, "window", "Window", "Thin glass in a wooden frame.", Plain),
    it(Blocks, "ladder", "Ladder", "Leans well. Falls better.", Plain),
    it(Blocks, "scaffold", "Scaffolding", "Light steel legs under a wooden deck. Stacks.", Plain),
    it(Blocks, "fence", "Fence", "Good neighbours have one.", Plain),
    it(Blocks, "brickwall", "Brick Wall", "A solid piece of house.", Plain),
    it(Blocks, "column", "Column", "Fluted stone. Looks best with something on top.", Plain),
    it(Blocks, "arch", "Stone Arch", "Carries a safe without a groan. Room for two underneath.", Plain),
    it(Blocks, "roof", "Roof", "Tiled on top, boarded underneath.", Plain),
    it(Blocks, "armour", "Armour Plate", "Thick steel. Bullets bounce off, whatever their size.", Plain),
    it(Blocks, "glassblock", "Glass Block", "Thick glass. Takes a knock or two, then shatters.", Plain),
    it(Blocks, "tank", "Glass Tank", "Open on top. Fill it with anything you want to look at.", Plain),
    it(Blocks, "vat", "Steel Vat", "Holds anything, lava and acid included.", Plain),
    it(Blocks, "pipe", "Pipe", "Open at both ends. Lay a few in a row to lead liquids somewhere.", Plain),
    it(Blocks, "funnel", "Funnel", "Wide at the top, narrow at the bottom.", Plain),
    it(Blocks, "ring", "Concrete Ring", "A slice of drain big enough to roll around in.", Plain),
    it(Blocks, "bridge", "Rope Bridge", "Fasten both ends to something, then send somebody else first.", Plain),
    it(Blocks, "chain", "Chain", "Eight steel links. Fire doesn't bother it.", Plain),
    //
    it(Things, "truck", "Pickup Truck", "Activate to drive, flip to go the other way.", Truck),
    it(Things, "cart", "Hand Cart", "Two wheels and a handle.", Cart),
    it(Things, "deck", "Skateboard", "Radical.", Deck),
    it(Things, "wheel_big", "Truck Wheel", "Hinge it to something.", Plain),
    it(Things, "wheel_wood", "Cart Wheel", "Old, wooden, and still going round.", Plain),
    it(Things, "tyre", "Old Tyre", "Bounces further than you'd think.", Plain),
    it(Things, "ball", "Rubber Ball", "Boing.", Plain),
    it(Things, "bowling", "Bowling Ball", "Not boing.", Plain),
    it(Things, "bucket", "Bucket", "Holds small things. Fits on a cucumber.", Plain),
    it(Things, "chair", "Chair", "For sitting, or for wrestling.", Plain),
    it(Things, "table", "Table", "Sturdy enough to stand on.", Plain),
    it(Things, "cone", "Traffic Cone", "Safety first.", Plain),
    it(Things, "horn", "Gramophone", "Plays a jolly tune. Slows down with the world.", Horn),
    it(Things, "bell", "Bell", "Rings when you hit it.", Bell),
    it(Things, "duck", "Rubber Duck", "Squeaks. Floats. Judges.", Duck),
    it(Things, "tractor", "Tractor", "Slow, heavy, and climbs over almost anything.", Truck),
    it(Things, "boat", "Rowing Boat", "Floats. Holds two, if they don't argue.", Plain),
    it(Things, "umbrella", "Umbrella", "Slows a fall. Keep it the right way up.", Umbrella),
    it(Things, "piano", "Piano", "Switch it on for a little tune, or drop it for a big one.", Piano),
    it(Things, "sofa", "Sofa", "Seats two. Burns like a haystack.", Plain),
    it(Things, "bathtub", "Bathtub", "Holds water, or whatever else you like to bathe in.", Plain),
    it(Things, "fridge", "Fridge", "Nobody remembers what is in it.", Plain),
    it(Things, "safe", "Safe", "Locked, and nobody knows the number. Extremely heavy.", Plain),
    it(Things, "streetlamp", "Street Lamp", "Lights up the pavement.", Lamp),
    it(Things, "domino", "Domino", "One is furniture. Twenty are an evening.", Plain),
    it(Things, "cannonball", "Cannonball", "Solid iron, no moving parts.", Plain),
    it(Things, "wrecker", "Wrecking Ball", "Hang it up by its chain, pull it back and let go.", Plain),
    //
    it(Hidden, "piston_head", "Piston Head", "", Plain),
    it(Hidden, "press_plate", "Press Plate", "", Plain),
    it(Hidden, "blender_blade", "Blender Blade", "", Plain),
    it(Hidden, "wheel_small", "Small Wheel", "", Plain),
    it(Hidden, "bolt", "Bolt", "", Plain),
    it(Hidden, "cement", "Hard Cement", "", Plain),
    it(Hidden, "basalt", "Cold Lava", "", Plain),
    it(Hidden, "icelump", "Lump of Ice", "", Plain),
    it(Hidden, "plant_vine", "Vine", "", Act::Plant(0)),
    it(Hidden, "plant_sunflower", "Sunflower", "", Act::Plant(6)),
    it(Hidden, "plant_bean", "Beanstalk", "", Act::Plant(7)),
    it(Hidden, "plant_oak", "Oak Tree", "", Act::Plant(8)),
    it(Hidden, "plant_cactus", "Cactus", "", Act::Plant(9)),
    it(Hidden, "plant_snapper", "Snapper", "", Act::Plant(10)),
    it(Hidden, "plant_boom", "Boom Bush", "", Act::Plant(11)),
    it(Hidden, "plant_glow", "Glowcap", "", Act::Plant(12)),
    it(Hidden, "cobshell", "Exploding Cob", "", bomb(Blast::Fire, 9.0, 160.0, 400.0, 4.0)),
    it(Hidden, "flail_ball", "Spiked Ball", "", Plain),
    it(Hidden, "pebble", "Pebble", "", Plain),
    it(Hidden, "popcorn", "Popcorn", "", Plain),
    it(Hidden, "flareshell", "Flare", "", Flare),
    it(Hidden, "harpoon_bolt", "Harpoon", "", Plain),
    it(Hidden, "pomseed", "Pomegranate Seed", "", bomb(Blast::Fire, 1.0, 75.0, 230.0, 40.0)),
    it(Hidden, "turret_head", "Turret Gun", "", gun(Ammo::Bullet, 0.085, true, 1, 0.02, 3000.0, 170.0, 420.0, 160.0, Sfx::Smg, (46.0, 9.0), true)),
    it(Hidden, "servo_arm", "Servo Arm", "", Plain),
    it(Hidden, "hatch_panel", "Door Panel", "", Plain),
    it(Hidden, "pipe_low", "Pipe", "", Plain),
    it(Hidden, "wheel_huge", "Tractor Wheel", "", Plain),
];

type Painted = (folk::Doll, Vec<Arc<Sprite>>, Vec<Arc<Sprite>>);

/// All that can be spawned. The game's own items always come first and in the same order, those of
/// mods follow, so a number that is good now stays good when mods come or go behind it.
pub struct Book {
    pub items: Vec<Item>,
    pub liquids: Vec<Liquid>,
    /// How the liquids move, in the same order.
    pub flows: Vec<crate::phys::fluid::Flow>,
    keys: HashMap<&'static str, u16>,
    pictures: Vec<OnceLock<Arc<Sprite>>>,
    flipped: Vec<OnceLock<Arc<Sprite>>>,
    blades: Vec<Option<Blade>>,
    pub folk: Vec<Kin>,
    dolls: Vec<OnceLock<Painted>>,
    /// Does anything in it have rules?
    pub ruled: bool,
    /// Did a mod swap one of the liquids of the game?
    other_liquids: bool,
}

static BOOK: AtomicPtr<Book> = AtomicPtr::new(std::ptr::null_mut());

/// The book that is open right now. Old ones are never thrown away, so what they lend out stays good.
pub fn book() -> &'static Book {
    let p = BOOK.load(Ordering::Acquire);
    if !p.is_null() {
        // Safety: books are leaked on purpose, see `install`.
        return unsafe { &*p };
    }
    let new = Box::into_raw(Box::new(Book::new(Pack::default())));
    // Whoever comes first wins. The other one is dropped again before anybody saw it.
    match BOOK.compare_exchange(std::ptr::null_mut(), new, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => unsafe { &*new },
        Err(won) => unsafe {
            drop(Box::from_raw(new));
            &*won
        },
    }
}

/// Open a new book with what mods add to the game. Worlds that are already running count on the old
/// numbers, so save them first and load them again afterwards.
pub fn install(p: Pack) {
    let new = Book::new(p);
    // What looks the same in both of them only has to be painted, and kept, once.
    let old = book();
    if !new.other_liquids && !old.other_liquids {
        for i in (0..BASE.len()).filter(|&i| new.items[i].extra.is_none() && old.items[i].extra.is_none()) {
            for (from, to) in [(&old.pictures, &new.pictures), (&old.flipped, &new.flipped)] {
                if let Some(p) = from[i].get() {
                    let _ = to[i].set(p.clone());
                }
            }
        }
    }
    BOOK.store(Box::into_raw(Box::new(new)), Ordering::Release);
}

/// Everything that can be spawned.
pub fn items() -> &'static [Item] {
    &book().items
}

/// How many of the items are the game's own.
pub fn own() -> usize {
    BASE.len()
}

impl Book {
    fn new(p: Pack) -> Book {
        let mut items = BASE.to_vec();
        for new in p.items {
            match items[..BASE.len()].iter_mut().find(|i| i.key == new.key) {
                Some(old) => *old = new,
                None => items.push(new),
            }
        }
        let mut all = liquid::BASE.to_vec();
        let mut other_liquids = false;
        for new in p.liquids {
            match all[..liquid::BASE.len()].iter_mut().find(|l| l.key == new.key) {
                Some(old) => {
                    *old = new;
                    other_liquids = true;
                }
                None => all.push(new),
            }
        }
        let mut folk: Vec<Kin> = folk::SPECIES.iter().map(|sp| Kin { sp, sheet: None }).collect();
        folk.extend(p.folk);
        let mut keys = HashMap::new();
        for (i, it) in items.iter().enumerate() {
            keys.entry(it.key).or_insert(i as u16);
        }
        Book {
            other_liquids,
            ruled: items.iter().any(|i| !i.rules().is_empty()),
            flows: all.iter().map(|l| l.flow).collect(),
            liquids: all,
            keys,
            pictures: items.iter().map(|_| OnceLock::new()).collect(),
            flipped: items.iter().map(|_| OnceLock::new()).collect(),
            blades: items.iter().map(|i| i.extra.map_or_else(|| blade(i.key), |e| e.blade)).collect(),
            items,
            dolls: folk.iter().map(|_| OnceLock::new()).collect(),
            folk,
        }
    }
}

/// Everybody there is, by number.
pub fn species(s: usize) -> &'static folk::Species {
    let all = &book().folk;
    all.get(s).unwrap_or(&all[0]).sp
}

pub fn find_species(key: &str) -> Option<usize> {
    book().folk.iter().position(|k| k.sp.key == key)
}

/// Find an item by key.
pub fn find(key: &str) -> Option<u16> {
    book().keys.get(key).copied()
}

/// The unharmed picture of an item. Folk get an assembled portrait for the menu.
pub fn picture(i: u16) -> &'static Arc<Sprite> {
    let b = book();
    b.pictures[i as usize].get_or_init(|| Arc::new(painted(&b.items[i as usize], &b.liquids, &b.folk)))
}

/// What an item looks like among these liquids and folk.
pub fn painted(it: &Item, all: &[Liquid], people: &[Kin]) -> Sprite {
    match (it.extra, it.act) {
        (_, Act::Folk(s)) => match people.get(s) {
            Some(k) => crate::art::sheet::assembled(k.sp, &k.doll(), folk::Mood::Happy),
            None => Sprite::default(),
        },
        (Some(e), a) if !matches!(a, Act::Liquid(_)) => {
            let mut s = Sprite::clone(&e.pic);
            fill(&mut s, it, all);
            s
        }
        _ => original(it, all),
    }
}

/// The picture of one of the game's own things, no matter what mods made of it.
pub fn original(it: &Item, all: &[Liquid]) -> Sprite {
    match it.act {
        Act::Folk(s) => {
            let sp = &folk::SPECIES[s.min(folk::SPECIES.len() - 1)];
            crate::art::sheet::assembled(sp, &folk::doll(sp), folk::Mood::Happy)
        }
        Act::Liquid(k) => all.get(k as usize).map_or_else(Sprite::default, props2::drop_of),
        Act::Seed(k) => plants::seed(k as usize),
        Act::Plant(_) => plant::portrait(it.key).unwrap_or_default(),
        _ => {
            let mut s = props::draw(it.key);
            fill(&mut s, it, all);
            s
        }
    }
}

/// Show what is in the tank of an unharmed thing.
fn fill(s: &mut Sprite, it: &Item, all: &[Liquid]) {
    if let Some(l) = it.holds().and_then(|k| all.get(k as usize)) {
        props2::fill_window(s, it.window(), false, l.color, l.glow);
    }
}

/// The game's own items as they came, without anything mods did to them.
pub fn base() -> &'static [Item] {
    BASE
}

/// The same picture facing left.
pub fn picture_flipped(i: u16) -> &'static Arc<Sprite> {
    book().flipped[i as usize].get_or_init(|| Arc::new(picture(i).mirrored()))
}

/// Painted dolls, one per species.
pub fn doll(s: usize) -> &'static Painted {
    let b = book();
    let s = if s < b.folk.len() { s } else { 0 };
    b.dolls[s].get_or_init(|| {
        let d = b.folk[s].doll();
        let right: Vec<_> = d.sprites.iter().map(|s| Arc::new(s.clone())).collect();
        let left = d.sprites.iter().map(|s| Arc::new(s.mirrored())).collect();
        (d, right, left)
    })
}

/// A pointed or edged item.
#[derive(Clone, Copy, Debug)]
pub struct Blade {
    /// The point, in sprite pixels facing right, and the direction it stabs in.
    pub tip: (f32, f32),
    pub dir: (f32, f32),
    /// How deep it can go. 0 = no point to stab with.
    pub len: f32,
    /// Cutting power of the edge. 0 = blunt.
    pub edge: f32,
}

pub fn blade(key: &str) -> Option<Blade> {
    let b = |tip, dir, len, edge| Some(Blade { tip, dir, len, edge });
    match key {
        "knife" => b((22.0, 1.8), (1.0, 0.0), 15.0, 0.9),
        "machete" => b((37.5, 3.5), (1.0, 0.0), 26.0, 1.7),
        "sickle" => b((21.0, 17.0), (-0.65, 0.76), 6.0, 1.3),
        "scythe" => b((22.0, 25.0), (-0.8, 0.6), 14.0, 2.4),
        "hatchet" => b((26.0, 13.0), (0.0, 1.0), 0.0, 3.0),
        "pitchfork" => b((62.0, 6.5), (1.0, 0.0), 15.0, 0.0),
        "stake" => b((54.0, 2.5), (1.0, 0.0), 44.0, 0.0),
        "rake" => b((58.5, 0.0), (0.0, -1.0), 5.0, 0.0),
        "shovel" => b((60.0, 5.5), (1.0, 0.0), 9.0, 0.9),
        "bolt" => b((24.0, 1.5), (1.0, 0.0), 21.0, 0.0),
        "cleaver" => b((27.0, 12.0), (0.0, 1.0), 0.0, 2.4),
        "sabre" => b((51.0, 1.0), (1.0, -0.2), 22.0, 1.9),
        "spear" => b((79.5, 4.5), (1.0, 0.0), 30.0, 0.0),
        "battleaxe" => b((52.0, 25.0), (0.0, 1.0), 0.0, 3.3),
        "pickaxe" => b((35.5, 29.0), (-0.25, 1.0), 9.0, 0.0),
        // No direction: whichever point comes first.
        "star" => b((8.5, 8.5), (0.0, 0.0), 7.0, 0.7),
        "harpoon_bolt" => b((28.5, 2.5), (1.0, 0.0), 20.0, 0.0),
        k if k.starts_with("shot_") => b((22.0, 2.5), (1.0, 0.0), 4.0, 0.0),
        _ => None,
    }
}

/// [`blade`] by item number, for loops that ask every tick.
pub fn blade_of(i: u16) -> Option<&'static Blade> {
    book().blades[i as usize].as_ref()
}

/// [`grip`] by item number.
pub fn grip_of(i: u16) -> Option<(f32, f32, bool)> {
    let it = &items()[i as usize];
    it.extra.map_or_else(|| grip(it.key), |e| e.grip)
}

/// How many times heavier than its pixels something is. Some things are hollow, and an engine weighs
/// more than the bonnet around it.
pub fn heft(key: &str) -> f32 {
    match key {
        "truck" => 1.4,
        "duck" => 0.35,
        "ball" => 0.5,
        "barrel" => 0.4,
        "sandbag" => 6.0,
        "piano" => 2.0,
        "boat" => 1.2,
        "fridge" => 0.35,
        "bathtub" => 0.4,
        "popper" | "vacuum" | "musket" => 0.6,
        "bigcrow" | "pinelauncher" => 0.45,
        "chainsaw" | "railgun" => 0.4,
        "thresher" => 0.32,
        "aircannon" => 0.2,
        "flail_ball" => 0.3,
        "float" => 0.55,
        "sofa" => 1.6,
        _ => 1.0,
    }
}

/// Where a hand holds an item (sprite pixels, facing right), and whether it is aimed like a gun.
pub fn grip(key: &str) -> Option<(f32, f32, bool)> {
    Some(match key {
        "knife" => (2.5, 2.5, false),
        "machete" => (4.0, 4.0, false),
        "sickle" => (3.0, 22.0, false),
        "scythe" => (16.0, 5.0, false),
        "hatchet" => (4.0, 4.5, false),
        "pitchfork" => (18.0, 6.5, true),
        "stake" => (16.0, 2.5, true),
        "rake" => (16.0, 10.5, false),
        "shovel" => (14.0, 5.5, true),
        "mallet" => (5.0, 8.5, false),
        "sledge" => (7.0, 10.0, false),
        "bat" => (5.0, 3.5, false),
        "pan" => (4.0, 1.5, false),
        "chainsaw" => (6.0, 9.0, true),
        "pistol" => (2.5, 6.0, true),
        "revolver" => (2.0, 7.5, true),
        "smg" => (5.0, 7.0, true),
        "shotgun" => (9.0, 5.0, true),
        "rifle" => (14.0, 7.5, true),
        "harvester" => (18.0, 11.0, true),
        "thresher" => (2.0, 11.0, true),
        "nailer" => (4.0, 7.0, true),
        "crossbow" => (8.0, 10.0, true),
        "burner" => (28.0, 14.0, true),
        "cob" => (20.0, 12.0, true),
        "eel" => (7.0, 12.0, true),
        "sunbeam" => (8.0, 11.0, true),
        "frostbiter" => (7.0, 12.0, true),
        "pinecone" => (5.0, 8.0, false),
        "dynamite" => (9.0, 6.0, false),
        "torch" => (5.0, 3.5, false),
        "lighter" => (3.0, 7.0, false),
        "wateringcan" => (4.0, 10.0, true),
        "fuelcan" => (8.0, 3.0, false),
        "lantern" => (8.0, 1.0, false),
        "bucket" => (2.0, 2.0, false),
        "duck" => (7.0, 7.0, false),
        "brick" => (9.0, 4.5, false),
        "balloon" => (12.0, 30.0, false),
        "bell" => (11.0, 1.5, false),
        "cleaver" => (4.0, 3.0, false),
        "sabre" => (5.0, 8.5, false),
        "spear" => (24.0, 4.5, true),
        "battleaxe" => (8.0, 13.5, false),
        "pickaxe" => (6.0, 15.0, false),
        "crowbar" => (8.0, 7.5, false),
        "wrench" => (10.0, 6.0, false),
        "rollingpin" => (4.0, 4.5, false),
        "spikebat" => (5.0, 6.5, false),
        "flail" => (5.0, 2.5, false),
        "star" => (8.5, 8.5, false),
        "boomerang" => (4.0, 13.0, false),
        "drill" => (8.0, 14.0, true),
        "zapstick" => (6.0, 3.5, true),
        "brand" => (5.0, 6.5, true),
        "pocket" => (1.5, 5.0, true),
        "handcannon" => (2.0, 10.0, true),
        "autopistol" => (2.0, 7.0, true),
        "chopper" => (15.0, 12.0, true),
        "burst" => (18.0, 12.0, true),
        "musket" => (12.0, 7.5, true),
        "sawnoff" => (4.0, 8.0, true),
        "combine" => (17.0, 13.0, true),
        "bigcrow" => (21.0, 16.0, true),
        "railgun" => (10.0, 17.0, true),
        "slingshot" => (8.5, 18.0, true),
        "popper" => (12.0, 21.0, true),
        "pinelauncher" => (13.0, 16.0, true),
        "flaregun" => (3.0, 8.0, true),
        "harpoon" => (16.0, 13.0, true),
        "soaker" => (10.0, 17.0, true),
        "aircannon" => (12.0, 20.0, true),
        "nitrobottle" => (6.5, 6.0, false),
        "firebottle" => (5.5, 10.0, false),
        "pomegranate" => (9.0, 12.0, false),
        "sticky" => (8.5, 8.5, false),
        "smokepot" => (8.0, 11.0, false),
        "blackout" => (12.0, 6.0, false),
        "lavabomb" => (10.0, 9.5, false),
        "gluebomb" => (8.0, 13.0, false),
        "jar" => (10.0, 14.0, false),
        "umbrella" => (30.0, 42.0, false),
        "cannonball" => (8.0, 8.0, false),
        "pebble" => (3.0, 2.5, false),
        k if k.starts_with("seed_") => (4.0, 6.0, false),
        k if k.starts_with("shot_") => (3.0, 2.5, true),
        _ => return None,
    })
}

/// Does switching it on do anything?
pub fn usable(a: &Act) -> bool {
    !matches!(
        a,
        Act::Smart { knob: Knob::None, .. }
            | Act::Plain
            | Act::Battery
            | Act::Pad
            | Act::Eye
            | Act::Not
            | Act::And
            | Act::Bandage
            | Act::Cart
            | Act::Deck
            | Act::Inject(_)
            | Act::Liquid(_)
            | Act::Seed(_)
            | Act::Plant(_)
            | Act::Boomerang
            | Act::Umbrella
            | Act::Or
            | Act::Xor
            | Act::Delay
            | Act::Pulse
            | Act::Keys
            | Act::HeatEye
            | Act::Float
            | Act::Dynamo
    )
}

/// Can wires start or end here?
pub fn wirable(a: &Act) -> bool {
    !matches!(a, Act::Smart { wire: Wire::No, .. } | Act::Plain | Act::Folk(_) | Act::Bandage | Act::Cart | Act::Deck | Act::Inject(_) | Act::Balloon | Act::Liquid(_) | Act::Seed(_) | Act::Plant(_) | Act::Boomerang | Act::Umbrella | Act::Flask(_) | Act::Flare)
}

/// Does it need power, so that a blackout stops it?
pub fn electric(a: &Act) -> bool {
    match a {
        Act::Gun(g) => matches!(g.ammo, Ammo::Arc | Ammo::Beam | Ammo::Frost | Ammo::Rail),
        Act::Spring | Act::Bomb(_) | Act::Mine | Act::Pour(_) | Act::WaterBomb | Act::Torch | Act::Lighter | Act::Lantern | Act::Duck | Act::Horn | Act::Bell | Act::Smoke | Act::Gas | Act::Flare | Act::Piano => false,
        _ => wirable(a),
    }
}

/// Only sends, ignores what comes in.
pub fn is_source(a: &Act) -> bool {
    matches!(a, Act::Battery | Act::Button | Act::Lever | Act::Pad | Act::Eye | Act::Keys | Act::HeatEye | Act::Float | Act::Dynamo)
}

/// Turns a sprite point around with the sprite.
pub fn flip_pt(p: (f32, f32), w: i32, flip: bool) -> V2 {
    v2(if flip { w as f32 - p.0 } else { p.0 }, p.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_has_a_real_picture() {
        let missing = props::draw("no such thing");
        for (i, it) in base().iter().enumerate() {
            let p = picture(i as u16);
            assert!(**p != missing, "{} has no drawing", it.key);
            assert!(p.count() > 8, "{} is nearly empty", it.key);
            assert_eq!(base().iter().filter(|x| x.key == it.key).count(), 1, "{} listed twice", it.key);
        }
    }

    #[test]
    fn points_lie_on_or_next_to_the_drawing() {
        let mut bad = Vec::new();
        for (i, it) in base().iter().enumerate() {
            let p = picture(i as u16);
            let near = |x: f32, y: f32| (-2..=2).any(|dy| (-2..=2).any(|dx| p.get(x as i32 + dx, y as i32 + dy) != 0));
            if let Some(b) = blade(it.key) {
                bad.extend((!near(b.tip.0, b.tip.1)).then(|| format!("{} blade tip floats", it.key)));
            }
            if let Some(g) = grip(it.key) {
                bad.extend((!near(g.0, g.1)).then(|| format!("{} grip floats", it.key)));
            }
            if let Act::Gun(g) = it.act {
                bad.extend((!near(g.muzzle.0, g.muzzle.1)).then(|| format!("{} muzzle floats", it.key)));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
