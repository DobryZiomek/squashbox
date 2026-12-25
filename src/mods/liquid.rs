//! Liquids from mods.

use super::item::{title_of, Sheet};
use super::rules::{brew, BREWS};
use super::text::*;
use super::{keep, Names};
use crate::game::liquid::{Liquid, Sets};
use crate::phys::fluid::Flow;

pub const FIELDS: &[(&str, &str, &str)] = &[
    ("name", "What it is called on the shelf.", "Banana Milk"),
    ("about", "A sentence for the card that explains it.", "Shaken, not stirred."),
    ("replaces", "It takes the place of this liquid of the game.", "milk"),
    ("like", "Everything about it comes from this liquid, unless you say otherwise.", "milk"),
    ("colour", "Its colour.", "#f6e27a"),
    ("see-through", "How clear it is. Water has 62%, milk 5%.", "40%"),
    ("glow", "How much it shines by itself.", "50%"),
    ("thick", "How slowly it runs: water has 8%, honey 86%.", "30%"),
    ("weight", "Water has 1. Lighter things swim on heavier ones.", "1.2"),
    ("sticky", "Things that got some on them stick to each other. yes or no.", "yes"),
    ("wobbly", "Holds together like jelly.", "30%"),
    ("bounce", "How bouncy it is. Slime has some.", "20%"),
    ("does", "What it does to things: water, juice, milk, fuel, acid, frost, zest, fizz, graft, nap, slime, glue, toxic, lava, nitro, honey, steel, float or nothing.", "zest"),
    ("heat", "How warm it is when it is poured, in degrees.", "80"),
    ("dries", "Seconds until a lone drop is gone.", "20"),
    ("hardens after", "Turns solid so many seconds after it was poured.", "8"),
    ("hardens below", "Turns solid when it gets colder than this.", "0"),
    ("into", "The item it turns into. It lends its colours and its material.", "icelump"),
];

/// Read a liquid. It always turns out as something, because its number is given away already.
pub fn read(s: &Section, key: &'static str, model: Option<&Liquid>, names: &Names, notes: &mut Notes) -> Liquid {
    let known: Vec<&str> = FIELDS.iter().map(|f| f.0).collect();
    let mut sh = Sheet { s, notes };
    sh.strangers(&known, &[]);
    let old = model.unwrap_or(&crate::game::liquid::BASE[0]);
    let color = sh.paint("colour").unwrap_or(old.color) & 0xff_ffff;
    let f = old.flow;
    let thick = sh.share("thick", 1.0).map_or(f.thick, |x| x.clamp(0.0, 0.95));
    let stiff = sh.share("wobbly", 1.0).map_or(f.stiff, |x| x * 0.08);
    let flow = Flow {
        mass: sh.num("weight", 0.2, 12.0).unwrap_or(f.mass),
        thick,
        stiff,
        stiffen: f.stiffen,
        // Thick things hold on to what they touch.
        grip: if sh.s.get("thick").is_some() { (thick * 0.95).max(0.02) } else { f.grip },
        cling: sh.share("bounce", 1.0).map_or(f.cling, |x| x * 0.4),
        pull: f.pull,
        blend: f.blend,
        sticky: sh.yes("sticky").unwrap_or(f.sticky),
    };
    let does = sh.s.set("does").and_then(|set| {
        let b = brew(&set.value);
        if b.is_none() {
            sh.notes.add(set.line, format!("Liquids can't do \"{}\"{}", set.value, did_you_mean(&set.value, BREWS.iter().map(|b| b.0))));
        }
        b
    });
    let mut sets = old.sets;
    if let Some(x) = sh.num("hardens after", 0.5, 3600.0) {
        sets = Sets::After(x);
    }
    if let Some(x) = sh.num("hardens below", -190.0, 1500.0) {
        sets = Sets::Below(x);
    }
    let mut into = old.into;
    if let Some(set) = sh.s.set("into") {
        match names.an_item(&mut Words::of(&set.value)) {
            Ok(k) => into = k,
            Err(e) => sh.notes.add(set.line, e),
        }
    }
    if into.is_empty() && sets != Sets::Never {
        into = "cement";
    }
    let short = key.rsplit('/').next().unwrap_or(key);
    Liquid {
        key,
        name: keep(&sh.text("name", 40).unwrap_or_else(|| title_of(short))),
        desc: keep(&sh.text("about", 200).unwrap_or_default()),
        color,
        // Somebody who only says which colour it has wants to see that colour.
        clear: sh.share("see-through", 1.0).unwrap_or(if model.is_some() { old.clear } else { 0.14 }),
        glow: sh.share("glow", 1.0).unwrap_or(old.glow),
        flow,
        brew: does.unwrap_or(old.brew),
        heat: sh.num("heat", -190.0, 1500.0).unwrap_or(old.heat),
        dry: sh.num("dries", 1.0, 3600.0).unwrap_or(old.dry),
        sets,
        into,
    }
}
