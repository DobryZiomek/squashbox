//! Patchfolk from mods.

use super::item::{shades, title_of, Sheet};
use super::keep;
use super::text::*;
use crate::art::folk::{self, Skin, Species};
use crate::game::catalog::Kin;
use crate::gfx::pix::{dim, mix, Mat, Sprite};
use crate::gfx::png;
use crate::zip::Files;
use std::sync::Arc;

pub const FIELDS: &[(&str, &str, &str)] = &[
    ("name", "What they are called on the shelf.", "Banana"),
    ("about", "A sentence for the card that explains them.", "Slips on itself."),
    ("like", "Everything about them comes from these folk, unless you say otherwise.", "cuke"),
    ("skin", "The colour of head and body.", "yellow"),
    ("limbs", "The colour of arms and legs.", "brown"),
    ("inside", "The colour of the pulp.", "cream"),
    ("juice", "The colour of the juice.", "#fff07a"),
    ("pattern", "What the skin looks like: ribs, stripes, bumps, smooth, fibre, shell or stitched.", "smooth"),
    ("face", "Which face they have, from 1 to 5.", "3"),
    ("wide", "How wide they are.", "90%"),
    ("tall", "How long their arms and legs are.", "110%"),
    ("tough", "How much they can take.", "150%"),
    ("juicy", "How much juice they hold.", "100%"),
    ("leaks", "How fast they lose it.", "80%"),
    ("weight", "How heavy they are.", "90%"),
    ("friction", "0 is ice, 1 is rubber.", "0.2"),
    ("burns", "How easily they catch fire.", "100%"),
    ("voice", "How high their voice is.", "140%"),
    ("alive", "no makes a dummy of them. yes or no.", "yes"),
    ("picture", "A PNG file with all their parts, painted over the template from the Workshop.", "banana.png"),
];

const PATTERNS: [(&str, Skin); 9] = [
    ("ribs", Skin::Ribs),
    ("stripes", Skin::Stripes),
    ("bumps", Skin::Bumps),
    ("smooth", Skin::Smooth),
    ("plain", Skin::Smooth),
    ("fibre", Skin::Fibre),
    ("fiber", Skin::Fibre),
    ("shell", Skin::Shell),
    ("stitched", Skin::Stitched),
];

/// What a section says about somebody, and their picture if they have one of their own.
pub fn read(s: &Section, key: &'static str, model: Option<&Kin>, files: &Files, notes: &mut Notes) -> (Species, Option<Arc<Sprite>>) {
    let known: Vec<&str> = FIELDS.iter().map(|f| f.0).collect();
    let mut sh = Sheet { s, notes };
    sh.strangers(&known, &[]);
    let old = *model.map_or(&folk::SPECIES[0], |m| m.sp);
    let mut size = |key: &str, was: f32, lo: f32, hi: f32| sh.share(key, 5.0).map_or(was, |x| x.clamp(lo, hi));
    let (wide, tall) = (size("wide", old.wide, 0.55, 1.5), size("tall", old.tall, 0.65, 1.5));
    let (tough, volume, leak) = (size("tough", old.tough, 0.1, 5.0), size("juicy", old.volume, 0.0, 5.0), size("leaks", old.leak, 0.0, 5.0));
    let (density, burn, voice) = (size("weight", old.density, 0.2, 5.0), size("burns", old.burn, 0.0, 5.0), size("voice", old.voice, 0.3, 3.0));
    let skin = sh.s.set("pattern").and_then(|set| {
        let p = PATTERNS.iter().find(|p| p.0.eq_ignore_ascii_case(&set.value)).map(|p| p.1);
        if p.is_none() {
            sh.notes.add(set.line, format!("There is no pattern called {}{}", set.value, did_you_mean(&set.value, PATTERNS.iter().map(|p| p.0))));
        }
        p
    });
    let short = key.rsplit('/').next().unwrap_or(key);
    let sp = Species {
        key,
        name: keep(&sh.text("name", 40).unwrap_or_else(|| title_of(short))),
        desc: keep(&sh.text("about", 200).unwrap_or_default()),
        skin: skin.unwrap_or(old.skin),
        rind: sh.paint("skin").map_or(old.rind, shades),
        limb: sh.paint("limbs").map_or(old.limb, shades),
        pulp: sh.paint("inside").map_or(old.pulp, |c| [dim(c, 0.8) & 0xff_ffff, c, mix(c, 0xffffff, 0.4) & 0xff_ffff]),
        juice: sh.paint("juice").unwrap_or(old.juice),
        face: sh.num("face", 1.0, 5.0).map_or(old.face, |x| x as usize - 1),
        wide,
        tall,
        tough,
        volume,
        leak,
        density,
        fric: sh.num("friction", 0.0, 3.0).unwrap_or(old.fric),
        burn,
        voice,
        living: sh.yes("alive").unwrap_or(old.living),
    };
    // Somebody who looks like somebody painted by hand looks painted by hand. Other colours are for
    // those the game paints.
    let same = ["skin", "limbs", "inside", "pattern", "face", "picture"].iter().all(|k| s.set(k).is_none()) && (sp.wide, sp.tall) == (old.wide, old.tall);
    let sheet = painted(s, &sp, files, notes).or_else(|| model.filter(|_| same).and_then(|m| m.sheet.clone()));
    (sp, sheet)
}

/// The picture with all the parts, if the mod brings one along.
fn painted(s: &Section, sp: &Species, files: &Files, notes: &mut Notes) -> Option<Arc<Sprite>> {
    let set = s.set("picture").filter(|p| !p.value.is_empty())?;
    let Some((name, data)) = files.iter().find(|f| f.0.eq_ignore_ascii_case(&set.value)) else {
        let near = did_you_mean(&set.value, files.iter().map(|f| f.0.as_str()).filter(|f| f.to_lowercase().ends_with(".png")));
        notes.add(set.line, format!("There is no file called {} in the folder of this mod{near}", set.value));
        return None;
    };
    let p = match png::decode(data) {
        Ok(p) => p,
        Err(e) => {
            notes.add(set.line, format!("{name} {e}"));
            return None;
        }
    };
    let ((w, h), _) = folk::layout(&folk::doll(sp));
    if (p.w as i32, p.h as i32) != (w, h) {
        notes.add(set.line, format!("{name} has to be {w} by {h} pixels, like the template for these folk. This one is {} by {}. \"wide\" and \"tall\" change the template", p.w, p.h));
        return None;
    }
    let mut pic = Sprite::new(w, h);
    for (i, &c) in p.px.iter().enumerate().filter(|c| c.1 >> 24 >= 128) {
        pic.put((i % p.w) as i32, (i / p.w) as i32, c & 0xff_ffff, Mat::Rind);
    }
    Some(Arc::new(pic))
}
