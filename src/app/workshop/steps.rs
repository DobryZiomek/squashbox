//! The tab with rules: when something happens, and what the thing does then.

use super::*;
use crate::mods::text::RuleText;

struct Step {
    text: String,
    /// Where it is written, once it is.
    line: Option<usize>,
}

struct Chain {
    when: String,
    line: usize,
    steps: Vec<Step>,
}

/// The rules of the chosen thing the way they are being typed. Lines nobody has filled in yet only
/// exist here.
#[derive(Default)]
pub struct Chains {
    of: Option<(usize, u32)>,
    all: Vec<Chain>,
}

/// Words that begin a rule. No step may start with one of them.
const STARTS: [&str; 4] = ["when", "whenever", "every", "always"];

fn starts(s: &str) -> bool {
    let first = s.trim_start().split(|c: char| c.is_whitespace() || c == ':').next().unwrap_or("").to_lowercase();
    STARTS.contains(&first.as_str())
}

/// The beginning of a rule as it can be written down, whatever was typed so far.
fn proper_when(s: &str) -> String {
    let s: String = s.chars().filter(|c| !matches!(c, ':' | '#' | '"')).collect();
    let s = s.trim();
    if starts(s) { s.to_string() } else { format!("when {s}").trim().to_string() }
}

/// The same for a step. What would end the rule goes between quotes, and is complained about there.
fn proper_step(s: &str) -> String {
    let s = s.trim();
    if starts(s) || s.starts_with(['[', '|', '#']) { format!("\"{}\"", s.replace('"', "'")) } else { s.to_string() }
}

impl Chain {
    fn of(r: &RuleText) -> Chain {
        Chain { when: r.when.clone(), line: r.line, steps: r.steps.iter().map(|(n, t)| Step { text: t.clone(), line: Some(*n) }).collect() }
    }
}

enum Then {
    Text(usize, Option<usize>, String),
    List(usize, Option<usize>),
    Cut(usize, Option<usize>),
}

impl Workshop {
    /// Read the rules again if somebody else has changed something.
    fn catch_up(&mut self) {
        let Some(i) = self.at else { return };
        if self.chains.of != Some((i, self.round)) {
            let all = self.page.sections.get(i).map_or(vec![], |s| s.rules.iter().map(Chain::of).collect());
            self.chains = Chains { of: Some((i, self.round)), all };
        }
    }

    /// Write one rule down. The same place counts as one change while somebody is typing there.
    fn store_rule(&mut self, m: &mut Mod, k: usize, what: u64) {
        let (Some(i), Some(c)) = (self.at, self.chains.all.get(k)) else { return };
        let when = proper_when(&c.when);
        let steps: Vec<String> = c.steps.iter().map(|s| proper_step(&s.text)).collect();
        self.change(m, what, |m| m.doc.rule(i, k, &when, &steps));
        self.settle_rules(i);
    }

    /// Find out where everything is written now, without forgetting what isn't.
    fn settle_rules(&mut self, i: usize) {
        let Some(s) = self.page.sections.get(i) else { return };
        if s.rules.len() == self.chains.all.len() {
            for (c, r) in self.chains.all.iter_mut().zip(&s.rules) {
                c.line = r.line;
                let mut lines: Vec<usize> = r.steps.iter().map(|x| x.0).collect();
                lines.dedup();
                let mut lines = lines.into_iter();
                for x in &mut c.steps {
                    x.line = if x.text.trim().is_empty() { None } else { lines.next() };
                }
            }
            self.chains.of = Some((i, self.round));
        }
    }

    pub(super) fn reactions(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, r: Rect) {
        self.catch_up();
        ui.c.soft(r, alpha(0x1c1428, 150));
        let area = rect(r.x + 4, r.y + 3, r.w - 5, r.h - 6);
        let wide = area.w - 8;
        const LINE: i32 = 17;
        let wrong = |me: &Workshop, line: Option<usize>| line.and_then(|l| me.wrong(l)).map_or(vec![], |t| font::wrap(t, wide - 60));
        let high = |v: &[String]| if v.is_empty() { 0 } else { v.len() as i32 * font::LINE + 2 };
        // How tall everything is, together with what is wrong with it.
        type Bad = Vec<String>;
        // If all of it is on one line, only the last step complains.
        let alone = |c: &Chain| !c.steps.iter().any(|x| x.line == Some(c.line));
        let last = |c: &Chain, j: usize| c.steps[j + 1..].iter().all(|x| x.line != c.steps[j].line);
        let bad: Vec<(Bad, Vec<Bad>)> = self
            .chains
            .all
            .iter()
            .map(|c| (wrong(self, Some(c.line).filter(|_| alone(c))), (0..c.steps.len()).map(|j| wrong(self, c.steps[j].line.filter(|_| last(c, j)))).collect()))
            .collect();
        let box_of = |c: &Chain, b: &(Bad, Vec<Bad>)| 8 + (c.steps.len() as i32 + 2) * LINE + high(&b.0) + b.1.iter().map(|x| high(x)).sum::<i32>();
        let tall = self.chains.all.iter().zip(&bad).map(|(c, b)| box_of(c, b) + 5).sum::<i32>() + 26 + if self.chains.all.is_empty() { 44 } else { 0 };
        let mut down = self.down;
        let roll = ui.roll(area, tall, &mut down);
        let mut y = area.y - down;
        let mut then = None;
        if self.chains.all.is_empty() {
            let words = "Rules make things do something by themselves: when used, say \"Hello\". Or when touched by folk, explode 100. One thing can have as many as you like.";
            y += ui.prose(area.x + 4, y + 4, wide - 8, words, DIM).max(38) + 6;
        }
        for (k, (c, b)) in self.chains.all.iter().zip(&bad).enumerate() {
            let q = rect(area.x, y, wide, box_of(c, b));
            y += q.h + 5;
            // The one with the cursor has to notice clicks somewhere else, seen or not.
            let mine = (0..=c.steps.len() + 1).any(|j| ui.focus == nid("rule", k * 1000 + j));
            if (q.y + q.h < area.y || q.y > area.y + area.h) && !mine {
                continue;
            }
            ui.c.soft(q, INK);
            ui.c.soft(q.inset(1), solid(0x34264a));
            ui.c.rect(rect(q.x + 1, q.y + 2, 2, q.h - 4), solid(pal::AMBER));
            let mut at = q.y + 4;
            for j in 0..c.steps.len() + 2 {
                // First what it waits for, then all it does, then room for one step more.
                let step = j.checked_sub(1);
                let text = match step {
                    None => c.when.as_str(),
                    Some(j) => c.steps.get(j).map_or("", |x| x.text.as_str()),
                };
                let empty = vec![];
                let bad = match step {
                    None => &b.0,
                    Some(j) => b.1.get(j).unwrap_or(&empty),
                };
                let x = q.x + if j == 0 { 7 } else { 22 };
                let id = nid("rule", k * 1000 + j);
                if j > 0 {
                    ui.icon(Icon::Right, x - 10, at + 4, DIM);
                }
                let mut v = text.to_string();
                let line = rect(x, at, q.x + q.w - 36 - x, 15);
                let hint = if j == 0 { "when used" } else if j > c.steps.len() { "and then..." } else { "say \"Hello\"" };
                if ui.line(id, line, &mut v, hint, !bad.is_empty()) {
                    then = Some(Then::Text(k, step, v));
                }
                if ui.focus == id && ui.enter {
                    ui.enter = false;
                    // On to the next line.
                    ui.focus = if j <= c.steps.len() { nid("rule", k * 1000 + j + 1) } else { 0 };
                    ui.caret = usize::MAX;
                }
                let more = rect(q.x + q.w - 34, at, 15, 15);
                if ui.mini(id ^ 1, more, Icon::Dots, if j == 0 { ("What it waits for", "") } else { ("What it does", "") }) {
                    then = Some(Then::List(k, step));
                }
                let gone = rect(q.x + q.w - 18, at, 15, 15);
                if j == 0 {
                    if ui.mini(id ^ 2, gone, Icon::Trash, ("Take the whole rule out", "")) {
                        then = Some(Then::Cut(k, None));
                    }
                } else if j <= c.steps.len() && ui.mini(id ^ 2, gone, Icon::Close, ("Take this step out", "")) {
                    then = Some(Then::Cut(k, step));
                }
                at += LINE;
                for (i, l) in bad.iter().enumerate() {
                    ui.c.text(x + 2, at + i as i32 * font::LINE, l, solid(0xff9a88));
                }
                at += high(bad);
            }
        }
        let add = ui.button(uid("rule new"), rect(area.x, y + 2, 78, 17), "New rule", Look::Pumpkin);
        ui.unroll(uid("rule bar"), roll, &mut down);
        self.down = down;
        if add {
            let k = self.chains.all.len();
            self.list = Some((Want::When(k), Chooser::new(ui, "It waits for ...", chooser::events())));
        }
        let m = &mut s.mods[n];
        match then {
            Some(Then::Text(k, None, v)) => {
                self.chains.all[k].when = v;
                self.store_rule(m, k, nid("when", k));
            }
            Some(Then::Text(k, Some(j), v)) => {
                self.set_step(k, j, v);
                self.store_rule(m, k, nid("step", k * 1000 + j));
            }
            Some(Then::List(k, None)) => self.list = Some((Want::When(k), Chooser::new(ui, "It waits for ...", chooser::events()))),
            Some(Then::List(k, Some(j))) => self.list = Some((Want::Step(k, j), Chooser::new(ui, "And then ...", chooser::steps()))),
            Some(Then::Cut(k, step)) => {
                ui.focus = 0;
                match step {
                    Some(j) => {
                        self.chains.all[k].steps.remove(j);
                        self.store_rule(m, k, 0);
                    }
                    None => {
                        self.chains.all.remove(k);
                        if let Some(i) = self.at {
                            self.change(m, 0, |m| m.doc.rule(i, k, "", &[]));
                            self.settle_rules(i);
                        }
                    }
                }
            }
            None => {}
        }
    }

    fn set_step(&mut self, k: usize, j: usize, v: String) {
        let steps = &mut self.chains.all[k].steps;
        match steps.get_mut(j) {
            Some(x) => x.text = v,
            None => steps.push(Step { text: v, line: None }),
        }
    }

    /// Somebody picked what a rule waits for.
    pub(super) fn begin_with(&mut self, ui: &mut Ui, m: &mut Mod, k: usize, v: &str) {
        self.catch_up();
        let new = k >= self.chains.all.len();
        let k = k.min(self.chains.all.len());
        if new {
            self.chains.all.push(Chain { when: v.to_string(), line: 0, steps: vec![] });
        } else {
            self.chains.all[k].when = v.to_string();
        }
        self.store_rule(m, k, 0);
        if new {
            // It has to do something as well.
            self.down = i32::MAX / 4;
            self.list = Some((Want::Step(k, 0), Chooser::new(ui, "And then ...", chooser::steps())));
        }
    }

    /// Somebody picked a step.
    pub(super) fn go_on_with(&mut self, ui: &mut Ui, m: &mut Mod, k: usize, j: usize, v: &str) {
        self.catch_up();
        if k >= self.chains.all.len() {
            return;
        }
        let j = j.min(self.chains.all[k].steps.len());
        self.set_step(k, j, v.to_string());
        self.store_rule(m, k, 0);
        // One can only ask for numbers that are there. All of this is one step to undo.
        let known = |s: &Section| s.sets.iter().any(|x| x.key == "number count");
        if let Some(i) = self.at.filter(|&i| v.starts_with("if ") && v.contains("count") && self.page.sections.get(i).is_some_and(|s| !known(s))) {
            let n = self.past.len();
            self.change(m, 0, |m| m.doc.set(Some(i), "number count", Some("0")));
            self.past.truncate(n);
        }
        // Most of them need a word or a number changed.
        ui.focus = nid("rule", k * 1000 + j + 1);
        ui.caret = usize::MAX;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_somebody_types_stays_one_rule() {
        for when in ["", "w", "when", "when used", "used: explode", "every 2 seconds", "always", "say \"x", "when # y", "[item x]", "|abc|", "name = x"] {
            for step in ["", "say \"Hello", "when used", "[item x]", "|ab|", "# no", "a, b; c", "x = 3", "every", "say \"a: b\"", "always: explode"] {
                let mut d = Doc::read("[item a]\nname = A\nwhen hit: shake\n\n[item b]\nname = B\n");
                d.rule(0, 1, &proper_when(when), &[proper_step(step), proper_step("explode 100")]);
                // Written twice, like while typing.
                d.rule(0, 1, &proper_when(when), &[proper_step(step), proper_step("explode 100")]);
                let p = d.quiet();
                assert_eq!(p.sections.len(), 2, "{when:?} {step:?} {d:?}");
                assert_eq!(p.sections[0].rules.len(), 2, "{when:?} {step:?} {d:?}");
                assert_eq!(p.sections[0].rules[1].steps.last().map(|s| s.1.as_str()), Some("explode 100"), "{when:?} {step:?}");
                assert_eq!(p.sections[1].get("name"), Some("B"));
                assert!(d.lines.len() <= 10, "{d:?}");
            }
        }
    }
}
