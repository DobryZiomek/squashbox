//! What things do by themselves, in words: `when hit 300: say "Ow", push away 200`.

use super::text::*;
use super::Names;
use crate::audio::Sfx;
use crate::game::catalog::{Blast, Bomb, Brew};
use crate::game::events::*;
use crate::game::fx::BitK;
use crate::game::DT;
use crate::gfx::pix::lit;
use crate::math::*;

/// Ways to begin a rule, as one would write them, and when they happen.
pub const EVENTS: &[(&str, &str)] = &[
    ("when used", "Somebody uses it: F, a click with the hand tool, or a finger on the trigger."),
    ("when switched on", "It goes on, by hand or by a signal."),
    ("when switched off", "It goes off again."),
    ("when hit 200", "Something bumps into it at least this fast, in pixels a second. A fall from head height is about 200."),
    ("when shot", "A bullet, nail or pellet finds it."),
    ("when broken", "It breaks, bursts or gets blown up. The last thing it ever does."),
    ("when touched by folk", "Folk, ground, things, an item, a material or a liquid touches it."),
    ("when folk near 80", "One of those comes this close, in pixels. A pumpkin is 64 tall."),
    ("when picked up", "The hand tool or one of the folk takes it."),
    ("when dropped", "They let go of it again."),
    ("when burning", "It catches fire."),
    ("when hot 100", "It gets this hot, in degrees."),
    ("when cold 0", "It gets this cold."),
    ("when wet", "It gets wet."),
    ("when shocked", "Electricity runs through it."),
    ("when signal", "A signal arrives over a wire."),
    ("when spawned", "Right after it came into the world."),
    ("every 2 seconds", "Again and again."),
    ("always", "All the time. Amounts count per second here."),
];

/// Things a rule can do.
pub const ACTIONS: &[(&str, &str)] = &[
    ("say \"Hello\"", "A speech bubble. {name} stands for one of its numbers."),
    ("sound Bell", "Any sound of the game. Then how loud and how high, in percent."),
    ("explode 120", "It blows up: how far, how hard, and fire, cold, implode, sparkle, blackout or splash LIQUID."),
    ("blast 80", "The same, but it stays unharmed itself."),
    ("splash water 60", "Drops of a liquid fly out all around."),
    ("pour milk 40 ahead 200", "A jet of a liquid: drops, direction, speed."),
    ("spawn pebble 3 up 300", "Makes other things: how many, direction, speed. \"lit\" switches them on."),
    ("become duck", "It turns into something else."),
    ("push up 300", "Up, down, left, right, ahead, back, top, bottom, random, to folk, over folk, to mouse, away or here. Then who: me, them, near 100, folk 100."),
    ("attract 200 900", "Pulls everything within so many pixels. \"repel\" pushes it away."),
    ("hurt 30 them", "Percent of a limb's health. Who: them, near 100, folk 100."),
    ("heal 50 them", "Makes folk feel better."),
    ("give zest them", "Injects a potion."),
    ("burn", "Sets fire to it, or to them, near 100 and so on."),
    ("heat 50", "So many degrees hotter. \"cool\" does the opposite."),
    ("freeze them", "Turns them to ice for a while."),
    ("douse", "Puts out its fire."),
    ("wet them", "Makes them wet."),
    ("shock 1 them", "Electricity."),
    ("zap 120", "Lightning jumps to somebody or something within reach."),
    ("spin 2", "Turns a second. Below zero: the other way round."),
    ("brake 50%", "Slows it down. In a rule with \"always\" so much of its speed is gone after a second."),
    ("balance", "Turns it upright. In a rule with \"always\" it stays that way."),
    ("light 120 yellow 0.3", "A flash: how far, which colour, how many seconds."),
    ("smoke 6", "Also: sparks, flames, embers, bubbles, stars, steam, dust, chips, notes, drops. Then how many, and a colour."),
    ("shake 4", "Shakes the screen."),
    ("scare 200", "Folk within reach get a fright."),
    ("toggle", "Switches it. Also \"switch on\" and \"switch off\"."),
    ("signal 0.5", "Sends a signal over its wires for so many seconds."),
    ("stick", "Glues it to whatever it touches."),
    ("weightless", "Takes its weight away. With \"off\" at the end it comes back, with \"toggle\" it switches."),
    ("ghost", "Nothing can touch it any more. Also with \"off\" or \"toggle\"."),
    ("pin", "Holds it in place. Also with \"off\" or \"toggle\"."),
    ("break", "Breaks it, or them."),
    ("crumble", "Turns it to dust."),
    ("vanish", "Gone without a trace."),
    ("set count 0", "Remembers a number under a name of its own."),
    ("add count 1", "Adds to such a number."),
    ("roll dice 1 6", "Any whole number from the first to the second."),
    ("wait 1", "The rest happens so many seconds later."),
    ("if held", "The rest happens only if this is so. \"unless\" for the opposite."),
];

/// What comes after `if` and `unless`.
pub const TESTS: &[(&str, &str)] = &[
    ("if on", "It is switched on."),
    ("if held", "Somebody holds it."),
    ("if chance 30%", "Three times out of ten."),
    ("if folk near 80", "One of those is this close."),
    ("if touching ground", "Something like that touches it."),
    ("if burning", "It is on fire. Also: wet, frozen."),
    ("if hot 100", "At least this hot. Also: cold 0."),
    ("if fast 200", "At least this fast."),
    ("if upright", "Its top points up."),
    ("if night", "It is dark. Also: day."),
    ("if signal", "A signal arrives right now."),
    ("if count > 3", "One of its numbers. Also with < and =."),
];

/// Everything liquids and potions do, by name.
pub const BREWS: [(&str, Brew, &str); 24] = [
    ("juice", Brew::Juice, "Folk are full of it, and soak it up when they run low."),
    ("water", Brew::Water, "Wets things and puts out fires, and the light in a head."),
    ("fuel", Brew::Fuel, "Burns, and so does whatever got some on it."),
    ("oil", Brew::Fuel, "The same as fuel."),
    ("zest", Brew::Zest, "Wakes folk up, and lights a wick that went out."),
    ("acid", Brew::Acid, "Eats holes into things and folk."),
    ("frost", Brew::Frost, "Freezes."),
    ("cold", Brew::Frost, "The same as frost."),
    ("fizz", Brew::Fizz, "Folk bubble for a while, and then they pop."),
    ("graft", Brew::Graft, "Closes wounds and lets rind grow back."),
    ("nap", Brew::Nap, "Sends folk to sleep."),
    ("sleep", Brew::Nap, "The same as nap."),
    ("milk", Brew::Milk, "Soothes sore folk, and helps against acid."),
    ("slime", Brew::Slime, "Slows down whatever is in it, and makes knees weak."),
    ("glue", Brew::Glue, "Whatever got some on it sticks to what it touches."),
    ("toxic", Brew::Toxic, "Folk wilt in it, and plants go wild."),
    ("lava", Brew::Lava, "Melts, burns and sets things on fire."),
    ("cement", Brew::Cement, "Sticks to things. Injected, it makes folk stiff for a while."),
    ("nitro", Brew::Nitro, "Explodes when it is hit, shot or heated. Injected, right away."),
    ("honey", Brew::Honey, "The same as slime."),
    ("mercury", Brew::Mercury, "Does nothing from outside. Injected, it is as bad as toxic."),
    ("steel", Brew::Steel, "Makes folk as hard as steel for half a minute."),
    ("float", Brew::Float, "Takes the weight off whatever gets enough of it."),
    ("nothing", Brew::Plain, "Only looks nice."),
];

pub fn brew(s: &str) -> Option<Brew> {
    let s = s.to_lowercase();
    BREWS.iter().find(|b| b.0 == s).map(|b| b.1)
}

/// A sound by its name.
pub fn sound(s: &str) -> Option<Sfx> {
    const OTHERS: [(&str, &str); 6] = [("crickets night", "Dusk"), ("waves ocean", "Sea"), ("traffic town", "City"), ("explosion bang", "Boom"), ("scream shout", "Yell"), ("shot gun", "Pistol")];
    let s = also(s, &OTHERS).unwrap_or(s).replace(' ', "");
    Sfx::ALL.iter().copied().find(|x| x.name().eq_ignore_ascii_case(&s))
}

pub fn no_sound(s: &str) -> String {
    format!("There is no sound called {s}{}", did_you_mean(s, Sfx::ALL.iter().map(|x| x.name())))
}

const DOTS: [(&str, BitK, u32); 12] = [
    ("smoke", BitK::Smoke, 0x8b8a93),
    ("sparks", BitK::Spark, 0xffd75e),
    ("flames", BitK::Flame, 0xffa53a),
    ("embers", BitK::Ember, 0xff8a3a),
    ("bubbles", BitK::Bubble, 0xbfeaf6),
    ("stars", BitK::Star, 0xffe28a),
    ("steam", BitK::Steam, 0xdfe6ee),
    ("dust", BitK::Dust, 0xb6ab8c),
    ("chips", BitK::Chip, 0xb98556),
    ("notes", BitK::Note, 0xffe28a),
    ("drops", BitK::Drop(Brew::Water), 0x6fb4e8),
    ("snores", BitK::Zed, 0xf4f1e4),
];

fn way(w: &mut Words) -> Option<Way> {
    const ALL: [(&[&str], Way); 15] = [
        (&["over folk", "above folk", "to above folk"], Way::Over),
        (&["to folk", "towards folk", "at folk"], Way::Folk),
        (&["to the mouse", "to mouse", "towards mouse", "at mouse"], Way::Mouse),
        (&["to them", "towards them", "at them"], Way::Them),
        (&["away from them", "away from me", "away"], Way::Away),
        (&["to me", "towards me", "here", "closer"], Way::Here),
        (&["up", "upwards"], Way::Up),
        (&["down", "downwards"], Way::Down),
        (&["left"], Way::Left),
        (&["right"], Way::Right),
        (&["ahead", "forward", "forwards"], Way::Ahead),
        (&["back", "backward", "backwards"], Way::Back),
        (&["top"], Way::Top),
        (&["bottom"], Way::Bottom),
        (&["random", "anywhere"], Way::Random),
    ];
    ALL.iter().find(|(words, _)| w.eat_any(words)).map(|x| x.1)
}

fn target(w: &mut Words, usual: At) -> At {
    w.eat_any(&["to", "for", "of"]);
    if w.eat_any(&["me", "itself", "self", "this", "it"]) {
        At::Me
    } else if w.eat_any(&["them", "whoever", "him", "her"]) {
        At::Them
    } else if w.eat_any(&["everything within", "everything near", "things near", "near", "around", "within"]) {
        At::Near(w.number().unwrap_or(100.0).clamp(1.0, 1500.0))
    } else if w.eat_any(&["folk near", "folk within", "folk"]) {
        At::Folk(w.number().unwrap_or(100.0).clamp(1.0, 1500.0))
    } else {
        usual
    }
}

/// Words that switch something to one side or the other. Nothing said means on.
fn side(w: &mut Words) -> Option<bool> {
    if w.eat("toggle") {
        None
    } else if w.eat("off") {
        Some(false)
    } else {
        w.eat("on");
        Some(true)
    }
}

/// `[fire|cold|implode|...]`, wherever it stands.
pub fn blast_kind(w: &mut Words, names: &Names) -> Result<Option<Blast>, String> {
    Ok(Some(if w.eat_any(&["fire", "fiery"]) {
        Blast::Fire
    } else if w.eat_any(&["cold", "frost", "ice", "freeze"]) {
        Blast::Cold
    } else if w.eat_any(&["implode", "pull", "suck"]) {
        Blast::Pull
    } else if w.eat_any(&["sparkle", "sparkles", "firework", "fireworks"]) {
        Blast::Sparkle
    } else if w.eat_any(&["doom", "nuke"]) {
        Blast::Doom
    } else if w.eat_any(&["blackout", "dark"]) {
        Blast::Dark
    } else if w.eat("splash") {
        Blast::Splash(names.a_liquid(w)?)
    } else {
        return Ok(None);
    }))
}

pub struct Reader<'a> {
    pub names: &'a Names<'a>,
    /// Numbers the thing keeps in mind, by name.
    pub nums: Vec<String>,
}

impl Reader<'_> {
    pub fn rule(&mut self, r: &RuleText, notes: &mut Notes) -> Option<Rule> {
        let when = match self.event(&r.when) {
            Ok(w) => w,
            Err(e) => {
                notes.add(r.line, e);
                return None;
            }
        };
        let mut then = Vec::new();
        for (line, text) in &r.steps {
            match self.action(text, when == When::Always) {
                Ok(d) => then.extend(d),
                Err(e) => notes.add(*line, e),
            }
        }
        if then.len() > 60 {
            notes.add(r.line, "That is too much for one rule. Only the first 60 steps count");
            then.truncate(60);
        }
        if then.is_empty() {
            if r.steps.is_empty() {
                notes.add(r.line, "Nothing happens here yet. Write what to do behind the colon");
            }
            return None;
        }
        Some(Rule { when, then })
    }

    /// `folk`, `metal`, `duck` and so on.
    fn whom(&self, w: &mut Words) -> Result<Whom, String> {
        w.eat_any(&["a", "an", "the", "any", "some"]);
        if let Some(k) = w.take(|s| self.names.own_item(s)) {
            return Ok(Whom::Item(k));
        }
        if w.eat_any(&["folk", "somebody", "someone", "anybody", "person", "people", "patchfolk"]) {
            return Ok(Whom::Folk);
        }
        if w.eat_any(&["ground", "land", "floor", "wall", "walls"]) {
            return Ok(Whom::Ground);
        }
        if w.eat_any(&["things", "thing", "something", "object", "objects"]) {
            return Ok(Whom::Things);
        }
        if w.eat_any(&["anything", "everything"]) {
            return Ok(Whom::Anything);
        }
        if let Some(k) = w.take(|s| self.names.liquid(s)) {
            return Ok(Whom::Liquid(k));
        }
        if let Some(m) = w.take(material) {
            return Ok(Whom::Made(m));
        }
        if let Some(k) = w.take(|s| self.names.item(s)) {
            return Ok(Whom::Item(k));
        }
        if w.done() {
            return Err("Who? Say folk, ground, things, anything, an item, a material or a liquid".into());
        }
        Err(format!("I don't know any \"{}\"{}", w.peek(), self.names.suggest(w.peek())))
    }

    pub fn event(&self, s: &str) -> Result<When, String> {
        let mut w = Words::of(s);
        if w.eat("always") {
            return self.end(w, When::Always);
        }
        if w.eat("every") {
            let n = w.number().unwrap_or(1.0);
            let unit = if w.eat_any(&["minute", "minutes"]) { 60.0 } else { 1.0 };
            w.eat("second");
            if n <= 0.0 {
                return Err("It has to be more than 0 seconds".into());
            }
            return self.end(w, When::Every((n * unit).clamp(DT, 3600.0)));
        }
        w.eat_any(&["whenever", "when"]);
        w.eat_any(&["it is", "it's", "it gets", "this is", "it", "this"]);
        let e = if w.eat_any(&["used", "use", "pressed", "clicked"]) {
            When::Used
        } else if w.eat_any(&["switched on", "turned on", "on"]) {
            When::On
        } else if w.eat_any(&["switched off", "turned off", "off"]) {
            When::Off
        } else if w.eat_any(&["hit", "bumped", "knocked"]) {
            When::Hit(w.number().unwrap_or(150.0).max(5.0))
        } else if w.eat("shot") {
            When::Shot
        } else if w.eat_any(&["broken", "breaks", "destroyed", "bursts"]) {
            When::Broken
        } else if w.eat_any(&["burning", "on fire", "burns", "lit"]) {
            When::Burning
        } else if w.eat_any(&["hot", "hotter than"]) {
            When::Hot(w.number().unwrap_or(100.0))
        } else if w.eat_any(&["cold", "colder than"]) {
            When::Cold(w.number().unwrap_or(0.0))
        } else if w.eat("wet") {
            When::Wet
        } else if w.eat_any(&["shocked", "electrified"]) {
            When::Shocked
        } else if w.eat_any(&["picked up", "grabbed", "taken", "held"]) {
            When::Grabbed
        } else if w.eat_any(&["dropped", "let go"]) {
            When::Dropped
        } else if w.eat_any(&["a signal arrives", "signal arrives", "signal", "signalled"]) {
            When::Signal
        } else if w.eat_any(&["spawned", "made", "placed", "born"]) {
            When::Spawned
        } else if w.eat_any(&["touched by", "touches", "touching", "touched"]) {
            if w.done() { When::Touched(Whom::Anything) } else { When::Touched(self.whom(&mut w)?) }
        } else {
            let near = w.eat("near");
            let all: Vec<&str> = EVENTS.iter().flat_map(|e| e.0.split_whitespace().nth(1)).collect();
            let word = w.peek().to_string();
            let who = self.whom(&mut w).map_err(|_| if word.is_empty() { "When? For example: when used".to_string() } else { format!("I don't know when \"{word}\" is{}", did_you_mean(&word, all)) })?;
            if !near && !w.eat_any(&["is near", "near", "comes near", "within", "is within", "closer than"]) {
                return Err("What about them? Write it like this: when folk near 80".into());
            }
            if matches!(who, Whom::Liquid(_) | Whom::Ground) {
                return Err("That works with folk and things only. Try \"touched by\" instead".into());
            }
            When::Near(who, w.number().unwrap_or(100.0).clamp(1.0, 1500.0))
        };
        self.end(w, e)
    }

    /// Nothing may be left over.
    fn end<T>(&self, w: Words, x: T) -> Result<T, String> {
        if w.done() { Ok(x) } else { Err(format!("I don't understand \"{}\" at the end", w.rest())) }
    }

    fn test(&self, w: &mut Words) -> Result<(bool, Test), String> {
        let yes = !w.eat("not");
        w.eat_any(&["it is", "it's", "it"]);
        let yes = yes != w.eat("not");
        let t = if w.eat_any(&["switched on", "on"]) {
            Test::On
        } else if w.eat_any(&["switched off", "off"]) {
            return Ok((!yes, Test::On));
        } else if w.eat("signal") {
            Test::Signal
        } else if w.eat_any(&["held", "in a hand"]) {
            Test::Held
        } else if w.eat("wet") {
            Test::Wet
        } else if w.eat("dry") {
            return Ok((!yes, Test::Wet));
        } else if w.eat_any(&["burning", "on fire"]) {
            Test::Burning
        } else if w.eat("frozen") {
            Test::Frozen
        } else if w.eat_any(&["hot", "hotter than"]) {
            Test::Hot(w.number().unwrap_or(100.0))
        } else if w.eat_any(&["cold", "colder than"]) {
            Test::Cold(w.number().unwrap_or(0.0))
        } else if w.eat_any(&["fast", "faster than", "moving"]) {
            Test::Fast(w.number().unwrap_or(60.0))
        } else if w.eat_any(&["slow", "slower than", "still"]) {
            return Ok((!yes, Test::Fast(w.number().unwrap_or(20.0))));
        } else if w.eat("upright") {
            Test::Upright
        } else if w.eat("night") {
            Test::Night
        } else if w.eat("day") {
            return Ok((!yes, Test::Night));
        } else if w.eat("chance") {
            Test::Chance((w.number().ok_or("How likely? For example: if chance 30%")? / 100.0).clamp(0.0, 1.0))
        } else if w.eat_any(&["touching", "touches"]) {
            Test::Touching(self.whom(w)?)
        } else if let Some(n) = self.nums.iter().position(|n| n.eq_ignore_ascii_case(w.peek())) {
            w.skip();
            w.eat("is");
            let cmp = if w.eat_any(&["<", "less than", "below", "under"]) {
                Cmp::Less
            } else if w.eat_any(&[">", "more than", "above", "over"]) {
                Cmp::More
            } else {
                w.eat_any(&["=", "=="]);
                Cmp::Same
            };
            Test::Number(n as u8, cmp, w.number().ok_or("Compare it with a number, like this: if count > 3")?)
        } else {
            let near = w.eat("near");
            let word = w.peek().to_string();
            let next = w.rest().split_whitespace().nth(1).unwrap_or("").to_string();
            if ["<", ">", "=", "==", "more", "less", "above", "below", "over", "under"].contains(&next.as_str()) {
                return Err(format!("There is no number called \"{word}\" yet. This makes one: number {word} = 0"));
            }
            let all: Vec<&str> = TESTS.iter().flat_map(|e| e.0.split_whitespace().nth(1)).chain(["wet", "dry", "off", "frozen", "cold", "day", "still"]).chain(self.nums.iter().map(|n| n.as_str())).collect();
            let who = self.whom(w).map_err(|_| if word.is_empty() { "If what? For example: if held".to_string() } else { format!("I can't tell whether something is \"{word}\"{}", did_you_mean(&word, all)) })?;
            if !near && !w.eat_any(&["is near", "near", "within", "is within", "closer than"]) {
                return Err("What about them? Write it like this: if folk near 80".into());
            }
            Test::Near(who, w.number().unwrap_or(100.0).clamp(1.0, 1500.0))
        };
        Ok((yes, t))
    }

    /// Where a number of that name is kept.
    pub fn slot(&mut self, name: &str) -> Result<u8, String> {
        if let Some(n) = self.nums.iter().position(|n| n.eq_ignore_ascii_case(name)) {
            return Ok(n as u8);
        }
        if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') || name.starts_with(|c: char| c.is_ascii_digit()) {
            return Err("A number needs a name of letters, like \"set count 0\"".into());
        }
        if self.nums.len() >= NUMBERS {
            return Err(format!("One thing can only remember {NUMBERS} numbers"));
        }
        self.nums.push(name.to_string());
        Ok(self.nums.len() as u8 - 1)
    }

    /// One step. In a rule that always holds, amounts count per second.
    pub fn action(&mut self, s: &str, always: bool) -> Result<Vec<Do>, String> {
        let mut w = Words::of(s);
        let k = if always { DT } else { 1.0 };
        w.eat("then");
        // Conditions first, there can be several in one go.
        let unless = w.eat("unless");
        if unless || w.eat("if") {
            let mut all = Vec::new();
            loop {
                let (yes, t) = self.test(&mut w)?;
                all.push(Do::If(yes != unless, t));
                if w.done() {
                    return Ok(all);
                }
                if w.eat("or") {
                    return Err("Only one thing at a time. Write two rules instead of \"or\"".into());
                }
                if !w.eat("and") {
                    return Err(format!("I don't understand \"{}\" at the end. Put a comma between the condition and what to do", w.rest()));
                }
                if unless {
                    return Err("Write \"unless\" twice instead of \"and\"".into());
                }
            }
        }
        let one = |d: Do| Ok::<_, String>(d);
        let to = |at: At, e: Effect| Ok::<_, String>(Do::To(at, e));
        let word = w.peek().to_string();
        let d = if w.eat("wait") {
            one(Do::Wait(w.number().unwrap_or(1.0).clamp(0.0, 3600.0)))
        } else if w.eat("say") {
            let t = w.text();
            if t.trim().is_empty() {
                return Err("Say what? Put it in quotes: say \"Hello\"".into());
            }
            one(Do::Say(super::keep(&t.chars().take(160).collect::<String>())))
        } else if w.eat("sound") || w.eat("play") {
            let s = w.take(sound).ok_or_else(|| no_sound(w.peek()))?;
            let mut part = |usual: f32, lo: f32, hi: f32| w.number().map_or(usual, |x| if x.abs() <= 4.0 { x } else { x / 100.0 }).clamp(lo, hi);
            one(Do::Sound(s, part(1.0, 0.0, 1.0), part(1.0, 0.2, 4.0)))
        } else if w.eat_any(&["explode", "blow up"]) {
            self.bomb(&mut w).map(Do::Explode)
        } else if w.eat("blast") {
            self.bomb(&mut w).map(Do::Blast)
        } else if w.eat("splash") {
            let l = self.names.a_liquid(&mut w)?;
            one(Do::Splash(l, (w.number().unwrap_or(40.0) * k).clamp(0.0, 300.0)))
        } else if w.eat_any(&["pour", "squirt"]) {
            let l = self.names.a_liquid(&mut w)?;
            let n = w.number().unwrap_or(if always { 90.0 } else { 20.0 });
            let dir = way(&mut w).unwrap_or(Way::Down);
            let v = w.number().unwrap_or(120.0);
            one(Do::Pour(l, (n * k).clamp(0.0, 60.0), dir, v.clamp(0.0, 900.0)))
        } else if w.eat_any(&["spawn", "make", "drop", "throw", "shoot"]) {
            let key = self.names.an_item(&mut w)?;
            let (mut n, mut speed, mut dir, mut lit) = (None, None, None, false);
            loop {
                if let Some(x) = w.number() {
                    if n.is_none() && dir.is_none() {
                        n = Some(x);
                    } else {
                        speed = Some(x);
                    }
                } else if let Some(d) = way(&mut w) {
                    dir = Some(d);
                } else if w.eat_any(&["lit", "switched on", "burning"]) {
                    lit = true;
                } else if !w.eat_any(&["at", "speed", "with speed"]) {
                    break;
                }
            }
            let way = dir.unwrap_or(if speed.is_some() { Way::Random } else { Way::Up });
            let speed = speed.unwrap_or(if dir.is_some() { 150.0 } else { 60.0 });
            one(Do::Spawn { key, n: n.unwrap_or(1.0).clamp(1.0, 40.0) as u32, way, speed: speed.clamp(0.0, 4000.0), lit })
        } else if w.eat_any(&["become", "turn into"]) {
            one(Do::Become(self.names.an_item(&mut w)?))
        } else if w.eat_any(&["push", "move", "jump"]) {
            let dir = way(&mut w).unwrap_or(if word.eq_ignore_ascii_case("jump") { Way::Up } else { Way::Away });
            let v = w.number().unwrap_or(if always { 600.0 } else { 250.0 });
            // Pushing somebody else away is what one means by that.
            let usual = if matches!(dir, Way::Away | Way::Here) && !word.eq_ignore_ascii_case("jump") { At::Them } else { At::Me };
            to(target(&mut w, usual), Effect::Push(dir, (v * k).clamp(-4000.0, 4000.0)))
        } else if w.eat_any(&["attract", "repel"]) {
            let r = w.number().unwrap_or(150.0).clamp(1.0, 1500.0);
            let v = w.number().unwrap_or(if always { 900.0 } else { 300.0 }).clamp(-60_000.0, 60_000.0);
            let v = if always { v } else { v / DT };
            one(Do::Attract(r, if word.eq_ignore_ascii_case("repel") { -v } else { v }))
        } else if w.eat_any(&["hurt", "damage"]) {
            let x = w.number().unwrap_or(20.0).clamp(0.0, 1000.0) * k;
            to(target(&mut w, At::Them), Effect::Hurt(x))
        } else if w.eat("heal") {
            let x = w.number().unwrap_or(50.0).clamp(0.0, 1000.0) * k;
            to(target(&mut w, At::Them), Effect::Heal(x))
        } else if w.eat_any(&["give", "inject"]) {
            let b = w.take(brew).ok_or_else(|| format!("There is no potion called {}{}", w.peek(), did_you_mean(w.peek(), BREWS.iter().map(|b| b.0))))?;
            to(target(&mut w, At::Them), Effect::Give(b))
        } else if w.eat_any(&["burn", "ignite", "set fire"]) {
            to(target(&mut w, At::Me), Effect::Burn)
        } else if w.eat_any(&["heat", "cool"]) {
            let x = w.number().unwrap_or(50.0).clamp(-2000.0, 2000.0) * k;
            to(target(&mut w, At::Me), Effect::Heat(if word.eq_ignore_ascii_case("cool") { -x } else { x }))
        } else if w.eat("freeze") {
            to(target(&mut w, At::Me), Effect::Freeze)
        } else if w.eat_any(&["douse", "extinguish", "put out"]) {
            to(target(&mut w, At::Me), Effect::Douse)
        } else if w.eat_any(&["wet", "soak"]) {
            to(target(&mut w, At::Me), Effect::Wet)
        } else if w.eat_any(&["shock", "electrify"]) {
            let x = w.number().unwrap_or(1.0).clamp(0.0, 5.0);
            to(target(&mut w, At::Them), Effect::Shock(x))
        } else if w.eat_any(&["zap", "lightning"]) {
            one(Do::Zap(w.number().unwrap_or(120.0).clamp(10.0, 1000.0)))
        } else if w.eat("spin") {
            let x = w.number().unwrap_or(1.0).clamp(-10.0, 10.0) * std::f32::consts::TAU * k;
            to(target(&mut w, At::Me), Effect::Spin(x))
        } else if w.eat_any(&["brake", "slow down", "slow", "stop"]) {
            let p = w.number().unwrap_or(if word.eq_ignore_ascii_case("stop") { 100.0 } else { 50.0 }).clamp(0.0, 100.0) / 100.0;
            let keep = 1.0 - p;
            to(target(&mut w, At::Me), Effect::Brake(if always { keep.max(1e-6).powf(DT) } else { keep }))
        } else if w.eat("balance") {
            let p = w.number().unwrap_or(100.0).clamp(0.0, 400.0) / 100.0;
            to(target(&mut w, At::Me), Effect::Balance(if always { p * DT } else { p * 0.11 }))
        } else if w.eat_any(&["light", "flash"]) {
            let r = w.number().unwrap_or(100.0).clamp(4.0, 800.0);
            let c = w.take(colour).unwrap_or(0xffe8c2);
            let s = w.number().unwrap_or(0.2).clamp(DT, 20.0);
            one(Do::Light(r, glow(c, 1.2), if always { DT * 1.5 } else { s }))
        } else if let Some(&(_, bit, usual)) = DOTS.iter().find(|d| w.eat(d.0) || w.eat(d.0.trim_end_matches('s'))) {
            let n = w.number().unwrap_or(if always { 10.0 } else { 6.0 }).clamp(0.0, 600.0) * k;
            let c = w.take(colour).unwrap_or(usual);
            let shines = matches!(bit, BitK::Spark | BitK::Flame | BitK::Ember | BitK::Star | BitK::Note);
            one(Do::Bits(bit, n.min(120.0), if shines { lit(c, 230) } else { c }))
        } else if w.eat("shake") {
            one(Do::Shake(w.number().unwrap_or(4.0).clamp(0.0, 30.0)))
        } else if w.eat("scare") {
            one(Do::Scare(w.number().unwrap_or(200.0).clamp(1.0, 1500.0)))
        } else if w.eat_any(&["toggle", "switch over"]) {
            one(Do::Turn(None))
        } else if w.eat_any(&["switch on", "turn on", "on"]) {
            one(Do::Turn(Some(true)))
        } else if w.eat_any(&["switch off", "turn off", "off"]) {
            one(Do::Turn(Some(false)))
        } else if w.eat("signal") {
            one(Do::Send(w.number().unwrap_or(0.2).clamp(DT, 600.0)))
        } else if w.eat("stick") {
            one(Do::Stick)
        } else if w.eat("weightless") {
            let s = side(&mut w);
            to(target(&mut w, At::Me), Effect::Weightless(s))
        } else if w.eat("ghost") {
            let s = side(&mut w);
            to(target(&mut w, At::Me), Effect::Ghost(s))
        } else if w.eat("pin") {
            let s = side(&mut w);
            to(target(&mut w, At::Me), Effect::Pin(s))
        } else if w.eat("break") {
            to(target(&mut w, At::Me), Effect::Break)
        } else if w.eat("crumble") {
            to(target(&mut w, At::Me), Effect::Dust)
        } else if w.eat_any(&["vanish", "disappear", "remove"]) {
            to(target(&mut w, At::Me), Effect::Vanish)
        } else if w.eat_any(&["set", "add", "roll"]) {
            let name = w.peek().to_string();
            w.skip();
            let n = self.slot(&name)?;
            w.eat_any(&["to", "=", "random"]);
            let x = w.number().ok_or("It needs a number as well, like this: add count 1")?;
            match word.to_lowercase().as_str() {
                "set" => one(Do::Set(n, x)),
                "add" => one(Do::Add(n, x * k)),
                _ => {
                    let y = w.number().ok_or("From where to where? For example: roll dice 1 6")?;
                    one(Do::Roll(n, x.min(y), x.max(y)))
                }
            }
        } else {
            let all: Vec<&str> = ACTIONS.iter().flat_map(|a| a.0.split_whitespace().next()).chain(DOTS.iter().map(|d| d.0)).chain(["cool", "repel", "unless", "switch", "ignite", "jump"]).collect();
            return Err(format!("I don't know how to \"{word}\"{}", did_you_mean(&word, all)));
        }?;
        self.end(w, vec![d])
    }

    fn bomb(&self, w: &mut Words) -> Result<Bomb, String> {
        let mut kind = blast_kind(w, self.names)?;
        let r = w.number();
        let power = w.number();
        if kind.is_none() {
            kind = blast_kind(w, self.names)?;
        }
        let r = r.unwrap_or(120.0).clamp(5.0, 1500.0);
        let power = power.unwrap_or(r * 2.6).clamp(0.0, 3000.0);
        Ok(Bomb { kind: kind.unwrap_or(Blast::Fire), fuse: 0.0, radius: r, power, touchy: 99.0 })
    }
}

/// A colour as light, with this brightness.
pub fn glow(c: u32, k: f32) -> [f32; 3] {
    let part = |s: u32| (c >> s & 0xff) as f32 / 255.0;
    let top = part(16).max(part(8)).max(part(0)).max(0.05);
    [part(16), part(8), part(0)].map(|x| clamp01(x / top).powf(1.3) * k)
}
