//! The agents of a scenario's players: they answer the engine's questions from the
//! scenario's answers. A question takes the first answer that fits it, the head of the
//! player's queue if it does; one without an answer gets the engine's default, or with a
//! scenario that isn't strict what a willing player would say, and is noted, so that a
//! difference caused by an answer that went astray can be told from one of the engines.

use super::text;
use super::{Act, Name, Queue, Say, Seat, Step, Target};
use crate::game_guard::Progress;
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{ObjKind, Zone};
use mtg_engine::types::{Entity, ObjectId, PlayerId};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct Queued {
    pub turn: u32,
    pub step: Step,
    pub act: Act,
    /// The answers the scenario gives after it, before that player does anything else: nobody
    /// asks for them if the game doesn't allow it.
    pub with: Vec<(Queue, Say)>,
}

#[derive(Default)]
pub struct Player {
    pub acts: Vec<Queued>,
    pub targets: Vec<Say>,
    pub modes: Vec<Say>,
    pub choices: Vec<Say>,
    /// The targets given with the action being taken.
    pub given: Vec<Target>,
    /// The card (or the face of one) the player is casting, as the scenario names it.
    pub casting: Option<String>,
    /// The ability the player is activating or the land they're playing, as the scenario
    /// says it.
    pub doing: Option<String>,
    /// Mana they pay with is named among their choices: what was in their mana pool when
    /// last looked at.
    pub by_hand: Option<[u32; 6]>,
    /// The types of mana that were spent where they named another one in their pool.
    instead: Vec<usize>,
    /// That happened.
    pub swapped: bool,
    /// How much of what is divided each chosen recipient gets.
    amounts: Vec<(Entity, u32)>,
}

/// The attackers (with what each attacks) or blockers (with what each blocks) a player
/// declared, until it's known whether the game took the declaration.
pub enum Declared {
    Attackers(PlayerId, Vec<(ObjectId, Entity)>),
    Blockers(PlayerId, Vec<(ObjectId, ObjectId)>),
}

#[derive(Default)]
pub struct Script {
    pub players: Vec<Player>,
    pub names: Vec<String>,
    pub labels: BTreeMap<String, ObjectId>,
    pub strict: bool,
    /// Questions without an answer, answers out of order: where the script and the game
    /// may have parted.
    pub notes: Vec<String>,
    /// What the scenario asked for that couldn't be done.
    pub failures: Vec<String>,
    /// Answers the game can't take: whose, which (`mode 3`, `7`), and the failure.
    pub misfits: Vec<(PlayerId, Name, String)>,
    /// The scenario says the game refuses something, so a target it gives that can't be
    /// chosen isn't one for a later question.
    pub tries: bool,
    /// Answers that were next when the player had something to choose, and that name things
    /// there are but none of those to choose from. In a scenario that `tries`, that's how the
    /// game refuses an answer that no question takes after all.
    pub turned_away: Vec<(PlayerId, Say)>,
    /// The targets asked for: of which spell or ability, and in which words.
    pub targets_asked: Vec<(ObjectId, String)>,
    /// Players given as the target of the action being taken who can't be, where the
    /// question is about a player.
    pub protected: Vec<Target>,
    /// Every question and its answer.
    pub trace: Vec<String>,
    /// The last answer to whether to reveal a card for its miracle ability.
    pub miracle: Option<(String, bool)>,
    /// What a player just said yes to, if the last question was one of yes or no: whose it was
    /// (if the scenario says so), and the question.
    pub accepted: Option<(PlayerId, Option<ObjectId>, String)>,
    pub declared: Option<Declared>,
    /// What a player just said no to where the text goes on with what then happens: the
    /// question, its source, turn and step.
    pub declined: Option<(
        PlayerId,
        Option<ObjectId>,
        u32,
        mtg_engine::turn::Step,
        String,
    )>,
    /// A permanent the scenario starts with was offered to enter untapped for a cost.
    pub untap: bool,
    /// The spell or ability targets were last asked for.
    pub targeting: Option<ObjectId>,
    /// A choice of any number of objects was accepted because its answer comes with targets.
    pub naming: bool,
    /// Whose choice of some objects was just answered, and for which source.
    pub chose: Option<(PlayerId, ObjectId)>,
    /// What a player said about each of several things the question just answered was about
    /// (both of "sacrifice a permanent or discard a card"), for the next one: whose, the
    /// source, the answer.
    pub decided: Option<(PlayerId, Option<ObjectId>, bool)>,
    /// For a question about the first of two things to do ("Sacrifice a permanent? If you
    /// don't, you lose 3 life unless you discard a card"): whether the scenario answers it as
    /// whether to do either, then whether the first. Whose, the question, and whether so.
    pub together: Vec<(PlayerId, String, bool)>,
    /// Whether to change each target of the copy just asked about, where the answers go
    /// through them one by one ("no", "no", "yes").
    pub retargeting: Vec<(Entity, bool)>,
    /// The spell whose optional costs were last asked about.
    pub paying: Option<ObjectId>,
    /// Attacks and blocks (seat, turn, act) the scenario asked for of creatures that were
    /// there, where the rules allowed them none: scenarios try such on purpose.
    pub refused: Vec<(PlayerId, u32, Act)>,
}

pub struct ScriptedPlayer {
    pub script: Arc<Mutex<Script>>,
    pub progress: Arc<Progress>,
}

impl Agent for ScriptedPlayer {
    fn name(&self) -> &str {
        "scenario"
    }

    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        self.progress.see(g, p);
        let mut s = self.script.lock().unwrap_or_else(|e| e.into_inner());
        let a = s.answer(g, p, d);
        // The game answers for a player whose answer it can't take, so the scenario would go
        // on with something it didn't say.
        if let Some(why) = misfit(d, &a) {
            let d = brief(&format!("{d:?}"), 160);
            let what = format!(
                "T{} {:?} {p}: {why}: {a:?} to {d}",
                g.turn.number, g.turn.step
            );
            let name = match &a {
                Answer::Indices(v) => format!("mode {}", v.last().map_or(0, |i| i + 1)),
                Answer::Number(n) => n.to_string(),
                _ => String::new(),
            };
            s.misfits.push((p, name, what.clone()));
            s.failures.push(what);
        }
        if !matches!(d, Decision::Priority { .. }) {
            let d = brief(&format!("{d:?}"), 400);
            s.trace.push(format!(
                "T{} {:?} {p}: {d} => {a:?}",
                g.turn.number, g.turn.step
            ));
        }
        a
    }

    /// The scenario may answer it all the same: other engines ask.
    fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
        self.decide(g, p, d);
    }
}

/// Why the game can't take `a` as the answer to `d`, if it can't.
fn misfit(d: &Decision, a: &Answer) -> Option<&'static str> {
    let within = |n: usize, min: u32, max: u32| n >= min as usize && n <= max as usize;
    let distinct = |v: &[Entity]| (1..v.len()).all(|i| !v[..i].contains(&v[i]));
    let ok = match (d, a) {
        (_, Answer::Default) | (Decision::Priority { .. }, _) => true,
        (
            Decision::ChooseModes {
                modes,
                min,
                max,
                allow_repeat,
                available,
                pawprint_budget,
                combinations,
                ..
            },
            Answer::Indices(v),
        ) => {
            let mut sorted = v.clone();
            sorted.sort_unstable();
            let pawprints = |i: &usize| modes[*i].matches("{P}").count() as u32;
            if v.iter().any(|m| !available.contains(m)) {
                return Some("a mode can't be chosen");
            }
            within(v.len(), *min, *max)
                && (*allow_repeat || sorted.windows(2).all(|w| w[0] != w[1]))
                && pawprint_budget.is_none_or(|b| v.iter().map(pawprints).sum::<u32>() <= b)
                && combinations.as_ref().is_none_or(|c| c.contains(&sorted))
        }
        (
            Decision::ChooseX { min, max, .. } | Decision::ChooseNumber { min, max, .. },
            Answer::Number(n),
        ) => n >= min && n <= max,
        (
            Decision::ChooseCastingMethod { options, .. }
            | Decision::ChooseOption { options, .. }
            | Decision::ChooseReplacement { options },
            Answer::Index(i),
        ) => *i < options.len(),
        (Decision::ChoosePayment { options, .. }, Answer::Index(i)) => *i < options.len(),
        (Decision::NameCard { .. }, Answer::Text(t)) => {
            mtg_engine::choices::valid_card_name(t.trim(), None)
        }
        (Decision::OptionalCost { min, max, .. }, Answer::Number(n)) => {
            *n >= *min as i64 && max.is_none_or(|m| *n <= m as i64)
        }
        (Decision::OptionalCost { min, .. }, Answer::Bool(b)) => *b || *min == 0,
        (
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            }
            | Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            },
            Answer::Entities(v),
        ) => within(v.len(), *min, *max) && distinct(v) && v.iter().all(|e| candidates.contains(e)),
        (
            Decision::Divide {
                total,
                recipients,
                min_each,
                ..
            },
            Answer::Numbers(v),
        ) => {
            v.len() == recipients.len()
                && v.iter().all(|n| *n >= *min_each as i64)
                && v.iter().sum::<i64>() == *total as i64
        }
        (
            Decision::AssignCombatDamage {
                amount, recipients, ..
            },
            Answer::Numbers(v),
        ) => {
            v.len() == recipients.len()
                && v.iter().all(|n| *n >= 0)
                && v.iter().sum::<i64>() == *amount as i64
        }
        (Decision::Order { items, .. }, Answer::Indices(v)) => {
            let mut sorted = v.clone();
            sorted.sort_unstable();
            sorted == (0..items.len()).collect::<Vec<_>>()
        }
        // (Whether the game took a declaration is seen once it's made: `Script::declared`.)
        _ => true,
    };
    (!ok).then_some("an answer the question doesn't allow")
}

/// What an answer names, if it names something.
pub fn names(s: &Say) -> Option<Vec<Name>> {
    match s {
        Say::Pick(v) => Some(v.clone()),
        Say::PickAmount(n, _) => Some(vec![n.clone()]),
        _ => None,
    }
}

/// The first `n` characters of `s`.
pub fn brief(s: &str, n: usize) -> String {
    match s.char_indices().nth(n) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// Whether the object is a copy: of a spell or card, a token that's a copy of a card (it has a
/// card's name), or a card that's copying something (its name isn't its own).
pub fn is_copy(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    match o.kind {
        ObjKind::SpellCopy | ObjKind::CardCopy => true,
        ObjKind::Token => mtg_engine::card::CardDb::global()
            .get(&o.chars.name)
            .is_some(),
        ObjKind::Card => o
            .card
            .as_ref()
            .is_some_and(|c| !o.face_down && c.faces.iter().all(|f| f.chars.name != o.chars.name)),
        _ => false,
    }
}

/// Whether that name (or label, or began text for an ability on the stack) means the object:
/// a card that isn't a permanent or spell also by the name of a face it doesn't have there.
pub fn is_named(g: &Game, labels: &BTreeMap<String, ObjectId>, id: ObjectId, name: &str) -> bool {
    known_as(g, labels, id, name, true)
}

/// Whether the object counts as one of that name: not a card in a graveyard, say, by its back
/// face's or its Adventure's name (712.6a, 716.4). Its whole name ("Fire // Ice") does name it.
pub fn has_name(g: &Game, labels: &BTreeMap<String, ObjectId>, id: ObjectId, name: &str) -> bool {
    known_as(g, labels, id, name, false)
}

fn known_as(
    g: &Game,
    labels: &BTreeMap<String, ObjectId>,
    id: ObjectId,
    name: &str,
    other_faces: bool,
) -> bool {
    let o = g.obj(id);
    let mut name = name;
    if let Some(n) = name.strip_suffix("[no copy]") {
        if is_copy(g, id) {
            return false;
        }
        name = n.trim();
    }
    if let Some(n) = name.strip_suffix("[only copy]") {
        if !is_copy(g, id) {
            return false;
        }
        name = n.trim();
    }
    if let Some(l) = name.strip_prefix('@') {
        return labels
            .get(l)
            .is_some_and(|x| g.current(*x) == g.current(id));
    }
    if o.kind == ObjKind::StackAbility {
        let (t, src) = text::stack_object(g, id);
        // ("Stack ability": any ability on the stack.)
        return !name.is_empty()
            && (name == "stack ability"
                || name.eq_ignore_ascii_case(&src)
                || text::fit(&text::plain(name, &[&src]), &text::plain(&t, &[&src])) >= 80
                || text::printed_for(g, id, name));
    }
    if name.is_empty() {
        return !o.chars.has_a_name();
    }
    if o.chars.name.eq_ignore_ascii_case(name) {
        return true;
    }
    // ("Goblin" for a Goblin Token, 111.4.)
    let kind = o.chars.name.strip_suffix(" Token");
    if o.kind == ObjKind::Token && kind.is_some_and(|n| n.eq_ignore_ascii_case(name)) {
        return true;
    }
    // (A Room with both doors unlocked is told from one with one of them by its whole name.)
    if o.zone == Zone::Battlefield && o.chars.name.contains(" // ") {
        return false;
    }
    if o.chars.has_name(name) {
        return true;
    }
    if matches!(o.zone, Zone::Battlefield | Zone::Stack) {
        return false;
    }
    let is = |n: &str| n.eq_ignore_ascii_case(name);
    o.card
        .as_ref()
        .is_some_and(|c| is(&c.name) || other_faces && c.name.split(" // ").any(is))
}

impl Script {
    pub fn entity_is(&self, g: &Game, e: Entity, name: &str) -> bool {
        match e {
            Entity::Player(p) => {
                let n = name.strip_prefix("targetPlayer=").unwrap_or(name);
                self.names.get(p.idx()).is_some_and(|x| x == n)
            }
            Entity::Object(o) => is_named(g, &self.labels, o, name) || text::is_spell(g, o, name),
        }
    }

    /// The candidates (not in `used`) those names name, each a different one.
    fn resolve(&self, g: &Game, names: &[Name], from: &[Entity], used: &[Entity]) -> Vec<Entity> {
        let mut out: Vec<Entity> = Vec::new();
        for n in names {
            let (base, index) = match n.rsplit_once(':') {
                Some((b, i)) if i.parse::<usize>().is_ok() && !b.contains('{') => {
                    (b, i.parse::<usize>().unwrap_or(0))
                }
                _ => (n.as_str(), 0),
            };
            let found = from
                .iter()
                .filter(|e| !used.contains(e) && !out.contains(e) && self.entity_is(g, **e, base))
                .nth(index);
            // ("Gisa", of Gisa and Geralf.)
            let short = || {
                let begins = |e: &&Entity| match e {
                    Entity::Object(o) => {
                        let name = g.obj(*o).chars.name.to_lowercase();
                        let rest = name.strip_prefix(&base.to_lowercase());
                        rest.is_some_and(|r| r.starts_with([' ', ',']))
                    }
                    _ => false,
                };
                let mut of = from
                    .iter()
                    .filter(|e| !used.contains(e) && !out.contains(e));
                let one = of.clone().filter(begins).count() == 1;
                of.find(begins).filter(|_| one && base.len() >= 4)
            };
            if let Some(e) = found.or_else(short) {
                out.push(*e);
            }
        }
        out
    }

    /// Whether each of these names is of something there is: a player, or an object that isn't
    /// in a library (`hidden`: or is).
    pub fn are_there(&self, g: &Game, names: &[Name], hidden: bool) -> bool {
        let players = (0..g.players.len()).map(|i| Entity::Player(PlayerId(i as u8)));
        let objects = g.objects.iter().filter(|o| match o.zone {
            Zone::Library(_) => hidden && g.is_live(o.id),
            _ => g.is_live(o.id),
        });
        let all: Vec<Entity> = players
            .chain(objects.map(|o| Entity::Object(o.id)))
            .collect();
        self.resolve(g, names, &all, &[]).len() == names.len()
    }

    /// Notes that the player's next answer is none for a choice among `from`, of `max` at most,
    /// if it names what there is but can't be that choice ([`Script::turned_away`]).
    fn turn_away(
        &mut self,
        g: &Game,
        p: PlayerId,
        which: Which,
        (from, max): (&[Entity], u32),
        hidden: bool,
    ) {
        let tries = self.tries;
        let mut said = self.queue(p, which).iter().filter(|s| **s != Say::Yes);
        let Some(next) = said.next().filter(|_| tries).cloned() else {
            return;
        };
        let Some(names) = names(&next) else {
            return;
        };
        let fits =
            names.len() <= max as usize && self.resolve(g, &names, from, &[]).len() == names.len();
        if !fits && self.are_there(g, &names, hidden) {
            self.turned_away.push((p, next));
        }
    }

    fn note(&mut self, g: &Game, p: PlayerId, what: String) {
        let n = format!("T{} {:?} {p}: {what}", g.turn.number, g.turn.step);
        self.notes.push(n);
    }

    /// The first answer of a queue that `ok` takes, removed (`which` names the queue).
    fn take(
        &mut self,
        g: &Game,
        p: PlayerId,
        which: Which,
        ok: impl Fn(&Say) -> bool,
    ) -> Option<Say> {
        let q = self.queue(p, which);
        let i = q.iter().position(ok)?;
        let s = q.remove(i);
        if i > 0 {
            let ahead = format!("{:?}", q.first());
            self.note(g, p, format!("answer {s:?} used before {ahead}"));
        }
        Some(s)
    }

    fn queue(&mut self, p: PlayerId, which: Which) -> &mut Vec<Say> {
        let q = &mut self.players[p.idx()];
        match which {
            Which::Targets => &mut q.targets,
            Which::Modes => &mut q.modes,
            Which::Choices => &mut q.choices,
        }
    }

    /// Between `min` and `max` of `from` as the player's answers say, `first` queue first.
    fn pick(
        &mut self,
        g: &Game,
        p: PlayerId,
        from: &[Entity],
        bounds: (u32, u32),
        first: Which,
    ) -> Option<Vec<Entity>> {
        self.pick_which(g, p, from, bounds, first, false, "")
    }

    /// [`Script::pick`], where the player may have said already that they'll choose.
    fn pick_which(
        &mut self,
        g: &Game,
        p: PlayerId,
        from: &[Entity],
        (min, max): (u32, u32),
        first: Which,
        mut accepted: bool,
        prompt: &str,
    ) -> Option<Vec<Entity>> {
        let mut got: Vec<Entity> = Vec::new();
        let other = match first {
            Which::Targets => Which::Choices,
            _ => Which::Targets,
        };
        // An answer to another question, still to come, doesn't decline this one.
        let head = |s: &mut Self, w: Which| match s.queue(p, w).first().cloned() {
            // ("Yes, that one", to a choice of its own.)
            Some(Say::Yes)
                if min == 0 && matches!((w, first), (Which::Choices, Which::Choices)) =>
            {
                match s.queue(p, w).get(1).cloned() {
                    Some(Say::Pick(n)) => !s.resolve(g, &n, from, &[]).is_empty(),
                    _ => from.len() == 1,
                }
            }
            Some(Say::Pick(n)) => !s.resolve(g, &n, from, &[]).is_empty(),
            Some(Say::PickAmount(n, _)) => !s.resolve(g, &[n], from, &[]).is_empty(),
            // "None", to a question that may be declined, is the answer to it, if its own
            // queue says so.
            Some(Say::Stop) => min == 0 && w == first && !accepted,
            _ => false,
        };
        let turned = !head(self, first) && head(self, other);
        let order = if turned {
            [other, first]
        } else {
            [first, other]
        };
        for which in order {
            // (Once accepted, what declines is about a later question.)
            let settled = accepted;
            // (The targets of the only spell there is to cast aren't that spell.)
            if accepted && from.len() == 1 && prompt.starts_with("Cast a spell ") {
                break;
            }
            // Declining: "up to", "you may".
            if min == 0 && got.is_empty() && !settled {
                match self.queue(p, which).first() {
                    Some(Say::Stop) => {
                        self.queue(p, which).remove(0);
                        return Some(vec![]);
                    }
                    Some(Say::No) => {
                        self.queue(p, which).remove(0);
                        return Some(vec![]);
                    }
                    Some(Say::Yes) => {
                        // Accepting comes before saying which.
                        let next = self.queue(p, which).get(1).cloned();
                        let fits = match &next {
                            Some(Say::Pick(n)) => !self.resolve(g, n, from, &[]).is_empty(),
                            _ => true,
                        };
                        if fits || !matches!(first, Which::Targets) {
                            self.queue(p, which).remove(0);
                            accepted = true;
                        }
                    }
                    _ => {}
                }
            }
            let mut i = 0;
            let mut shared = false;
            while (got.len() as u32) < max {
                let Some(s) = self.queue(p, which).get(i).cloned() else {
                    break;
                };
                let names = match &s {
                    // (What is divided goes to those with a share; a name alone is another
                    // question's.)
                    Say::Pick(_) if shared => break,
                    Say::Pick(n) => n.clone(),
                    Say::PickAmount(n, _) => vec![n.clone()],
                    Say::Stop if settled && got.is_empty() => break,
                    Say::Stop if i == 0 && got.len() as u32 >= min => {
                        self.queue(p, which).remove(0);
                        // (Creatures tapped for convoke, or artifacts, in several goes.)
                        let more = match self.queue(p, which).first().cloned() {
                            Some(Say::Pick(n))
                                if prompt == "Tap creatures to convoke"
                                    || prompt == "Tap artifacts to improvise" =>
                            {
                                !self.resolve(g, &n, from, &got).is_empty()
                            }
                            _ => false,
                        };
                        if more {
                            continue;
                        }
                        return Some(got);
                    }
                    _ if got.is_empty() => {
                        i += 1;
                        continue;
                    }
                    _ => break,
                };
                let r = self.resolve(g, &names, from, &got);
                if r.is_empty() || (got.len() + r.len()) as u32 > max {
                    if !got.is_empty() {
                        break;
                    }
                    i += 1;
                    continue;
                }
                if i > 0 && got.is_empty() {
                    let ahead = format!("{:?}", self.queue(p, which).first());
                    self.note(g, p, format!("answer {s:?} used before {ahead}"));
                }
                if let Say::PickAmount(_, n) = &s {
                    shared = true;
                    for e in &r {
                        self.players[p.idx()].amounts.push((*e, *n));
                    }
                }
                got.extend(r);
                self.queue(p, which).remove(i);
                // (All that is crafted with is one answer, if it's enough.)
                if prompt.starts_with("Craft: ") && got.len() as u32 >= min {
                    break;
                }
            }
            if !got.is_empty() {
                break;
            }
        }
        if got.is_empty() && accepted {
            // Accepted, without saying which: there was one, or any will do.
            if from.len() > 1 {
                self.note(g, p, format!("any one taken of {}", from.len()));
            }
            return match prompt == "Choose an object to copy" {
                true => best_to_copy(g, from).map(|e| vec![e]),
                false => from.first().map(|e| vec![*e]),
            };
        }
        if got.is_empty() {
            return None;
        }
        if (got.len() as u32) < min {
            self.note(
                g,
                p,
                format!("only {} of {min} choices answered", got.len()),
            );
            for e in from {
                if (got.len() as u32) < min && !got.contains(e) {
                    got.push(*e);
                }
            }
        }
        Some(got)
    }

    /// The option an answer names.
    fn option(
        &mut self,
        g: &Game,
        p: PlayerId,
        source: Option<ObjectId>,
        options: &[String],
    ) -> Option<usize> {
        let src = source
            .map(|s| g.obj(s).chars.name.to_string())
            .unwrap_or_default();
        let at = |want: &str| -> Option<usize> {
            // Both halves of a split card: only what casts both.
            if let Some(both) = want.strip_prefix("Cast fused ") {
                let is = |o: &String| o.eq_ignore_ascii_case(&format!("Cast {both}"));
                return options.iter().position(is);
            }
            let i = text::best(
                want,
                options.iter().map(|o| (o.clone(), vec![src.as_str()])),
            );
            i.or_else(|| options.iter().position(|o| o.eq_ignore_ascii_case(want)))
                .or_else(|| mana_option(options, mana_letter(want)?))
                // ("a 1/5 creature", for "1/5".)
                .or_else(|| {
                    let size = |o: &&str| o.contains('/') && !o.contains(' ');
                    let of = |w: &str| options.iter().position(|o| o == w);
                    want.split(' ').filter(|w| size(w)).find_map(of)
                })
        };
        let n = self.queue(p, Which::Choices).len();
        for i in 0..n {
            let s = self.queue(p, Which::Choices)[i].clone();
            let found = match &s {
                Say::Pick(v) => v.first().and_then(|w| at(w)),
                Say::Number(x) => options.iter().position(|o| *o == x.to_string()),
                // (Past answers to questions that weren't asked, only what a "yes" is for.)
                Say::Yes if options.len() == 2 && (i == 0 || under(options)) => {
                    Some(yes_option(options))
                }
                Say::No if options.len() == 2 && (i == 0 || under(options)) => {
                    Some(1 - yes_option(options))
                }
                // (The usual cost, or the first of several others.)
                Say::Yes | Say::No if i == 0 && options[0].starts_with("pay the ") => {
                    Some(usize::from(s == Say::Yes))
                }
                _ => None,
            };
            if let Some(f) = found {
                self.queue(p, Which::Choices).remove(i);
                if i > 0 {
                    self.note(g, p, format!("answer {s:?} used out of order"));
                }
                return Some(f);
            }
        }
        if let Some(Say::Number(m)) = self.queue(p, Which::Modes).first().cloned() {
            if m >= 1 && m as usize <= options.len() {
                self.queue(p, Which::Modes).remove(0);
                return Some(m as usize - 1);
            }
        }
        None
    }

    /// "Add three mana in any combination of {R} and/or {G}": the engine asks for the mana one
    /// by one; other engines ask how much of each type, in the order of the text.
    fn mana_in_any_combination(&mut self, p: PlayerId, options: &[String]) {
        let q = &mut self.players[p.idx()].choices;
        let each: Vec<i64> = q
            .iter()
            .take(options.len())
            .map_while(|s| match s {
                Say::Number(n) => Some(*n),
                _ => None,
            })
            .collect();
        if options.len() < 2 || each.len() < options.len() {
            return;
        }
        let mana = |(o, n): (&String, &i64)| vec![Say::Pick(vec![o.clone()]); *n as usize];
        let one_by_one: Vec<Say> = options.iter().zip(&each).flat_map(mana).collect();
        q.splice(..options.len(), one_by_one);
    }

    /// The option that says what the scenario said of the action being taken.
    fn said_with_action(&self, p: PlayerId, options: &[String]) -> Option<usize> {
        let plain = |s: &str| s.to_lowercase().replace(" for ", " ");
        let doing = self.players[p.idx()].doing.as_ref()?;
        let said = plain(doing);
        let named = options.iter().position(|o| plain(o) == said);
        // The mana, of "{T}: Add {G}" for an ability that makes {G} or {U}.
        named.or_else(|| {
            let (_, made) = doing.split_once(": Add {")?;
            let (one, rest) = made.split_once('}')?;
            let only = !rest.starts_with(['{', ',']) && !rest.starts_with(" or ");
            mana_option(options, one).filter(|_| only)
        })
    }

    fn given_targets(&mut self, g: &Game, p: PlayerId, from: &[Entity], max: u32) -> Vec<Entity> {
        let mut got: Vec<Entity> = Vec::new();
        let mut left = Vec::new();
        let given = std::mem::take(&mut self.players[p.idx()].given);
        for t in given {
            let e = match &t {
                _ if got.len() as u32 >= max => None,
                Target::Player(s) => {
                    let e = Entity::Player(PlayerId(*s));
                    (from.contains(&e) && !got.contains(&e)).then_some(e)
                }
                Target::Name(n) | Target::Amount(n, _) => self
                    .resolve(g, std::slice::from_ref(n), from, &got)
                    .first()
                    .copied(),
                Target::Mode(_) => None,
            };
            match e {
                // A slot that takes any number leaves the rest to the next ones only once
                // a name doesn't fit it.
                Some(e) if left.is_empty() => {
                    if let Target::Amount(_, n) = &t {
                        self.players[p.idx()].amounts.push((e, *n));
                    }
                    got.push(e);
                }
                _ => left.push(t),
            }
        }
        self.players[p.idx()].given = left;
        got
    }

    fn yes_no(&mut self, g: &Game, p: PlayerId, prompt: &str) -> bool {
        // A copy keeps its targets unless the scenario gives it others.
        if prompt == "Choose new targets for the copy?"
            && self.queue(p, Which::Choices).is_empty()
            && self.queue(p, Which::Targets).is_empty()
        {
            return false;
        }
        // A card already chosen to be played is played, unless the next answer says no.
        let offered = prompt
            .strip_prefix("Play ")
            .map(|x| x.split(" without ").next().unwrap_or(x).to_lowercase());
        if let Some(card) = offered {
            match self.queue(p, Which::Choices).first() {
                Some(Say::Pick(v)) if v.len() == 1 && v[0].to_lowercase() == card => {}
                Some(Say::Pick(_) | Say::PickAmount(..)) => return true,
                _ => {}
            }
        }
        // Another replacement effect was chosen to be asked about before this one: the answer
        // for this one comes after those for that.
        if let (true, Some(Say::Pick(v))) = (
            prompt.starts_with("Apply: "),
            self.queue(p, Which::Choices).first().cloned(),
        ) {
            let low = prompt.to_lowercase();
            let this = v.iter().any(|n| low.contains(&n.to_lowercase()));
            let there = g.battlefield.iter().map(|o| Entity::Object(*o));
            let there: Vec<Entity> = there.collect();
            let q = self.queue(p, Which::Choices);
            let yes_no = |s: &&Say| matches!(s, Say::Yes | Say::No);
            let n = q[1..].iter().take_while(yes_no).count();
            if !this && n >= 2 && !self.resolve(g, &v, &there, &[]).is_empty() {
                return self.queue(p, Which::Choices).remove(n) == Say::Yes;
            }
        }
        // (That one may be asked about as the card is drawn.)
        if prompt.starts_with("Reveal ") && prompt.ends_with(" as you draw it?") {
            let q = self.queue(p, Which::Choices);
            if let [Say::Pick(v), Say::Yes | Say::No, ..] = &q[..] {
                let v = v.clone();
                let mine = |o: &ObjectId| g.obj(*o).controller == p;
                let there = g.battlefield.iter().copied().filter(mine);
                let there: Vec<Entity> = there.map(Entity::Object).collect();
                if !self.resolve(g, &v, &there, &[]).is_empty() {
                    self.queue(p, Which::Choices).remove(0);
                }
            }
        }
        // Naming what's offered accepts it.
        if let Some(Say::Pick(v)) = self.queue(p, Which::Choices).first().cloned() {
            let low = prompt.to_lowercase();
            let hit = v.iter().position(|n| {
                let n = n.strip_prefix("Cast ").unwrap_or(n).to_lowercase();
                !n.is_empty() && n.len() > 3 && low.contains(&n)
            });
            if let Some(i) = hit {
                let q = self.queue(p, Which::Choices);
                // Which replacement effect, then whether to apply it.
                if prompt.starts_with("Apply: ") && matches!(q.get(1), Some(Say::Yes | Say::No)) {
                    q.remove(0);
                    return q.remove(0) == Say::Yes;
                }
                if v.len() == 1 {
                    q.remove(0);
                } else if let Some(Say::Pick(v)) = q.first_mut() {
                    v.remove(i);
                }
                return true;
            }
        }
        // So does naming the permanent to sacrifice.
        if prompt.starts_with("You may sacrifice ") {
            if let Some(Say::Pick(v)) = self.queue(p, Which::Choices).first().cloned() {
                let mine = |o: &ObjectId| g.obj(*o).controller == p;
                let own: Vec<Entity> = (g.battlefield.iter().copied().filter(mine))
                    .map(Entity::Object)
                    .collect();
                if !self.resolve(g, &v, &own, &[]).is_empty() {
                    return true;
                }
            }
        }
        match self.queue(p, Which::Choices).first().cloned() {
            Some(s @ (Say::Yes | Say::No)) => {
                self.queue(p, Which::Choices).remove(0);
                return s == Say::Yes;
            }
            Some(Say::Stop) => {
                self.queue(p, Which::Choices).remove(0);
                return false;
            }
            _ => {}
        }
        if let Some(s) = self.take(g, p, Which::Choices, |s| matches!(s, Say::Yes | Say::No)) {
            return s == Say::Yes;
        }
        // (None of what it's about, as in "you may sacrifice a land".)
        if self.queue(p, Which::Targets).first() == Some(&Say::Stop) {
            self.queue(p, Which::Targets).remove(0);
            return false;
        }
        let more =
            !self.queue(p, Which::Choices).is_empty() || !self.queue(p, Which::Targets).is_empty();
        self.note(g, p, format!("not answered: {prompt}"));
        // (What a player may do with the targets chosen for it is done, for other engines.)
        more || !self.strict || prompt.starts_with("You may return ")
    }

    /// Which of several cards to play one after the other: those named, in that order, and no
    /// others.
    fn which_to_play(&mut self, p: PlayerId, items: &[String]) -> Answer {
        let named = |s: &Say| match s {
            Say::Pick(v) => {
                // (Two of one name are two cards.)
                let mut at: Vec<usize> = Vec::new();
                for n in v {
                    let is = |k: &usize| !at.contains(k) && items[*k].eq_ignore_ascii_case(n);
                    let k = (0..items.len()).find(is)?;
                    at.push(k);
                }
                Some(at)
            }
            _ => None,
        };
        let q = self.queue(p, Which::Choices);
        let Some((i, mut order)) = q
            .iter()
            .enumerate()
            .find_map(|(i, s)| Some((i, named(s).filter(|v| !v.is_empty())?)))
        else {
            return Answer::Default;
        };
        let n = order.len();
        order.extend(
            (0..items.len())
                .filter(|k| !order.contains(k))
                .collect::<Vec<_>>(),
        );
        let say = |k: usize| if k < n { Say::Yes } else { Say::No };
        q.splice(i..=i, (0..items.len()).map(say));
        Answer::Indices(order)
    }

    /// The answers (yes or no) the player's choices begin with.
    fn said(&mut self, p: PlayerId) -> Vec<bool> {
        let q = self.queue(p, Which::Choices);
        q.iter()
            .map_while(|s| match s {
                Say::Yes => Some(true),
                Say::No => Some(false),
                _ => None,
            })
            .collect()
    }

    /// Whether the player's answers to this question, about the first of two things to do, are
    /// whether to do either, then which: each "yes" among them is followed by another answer
    /// of yes or no. Settled the first time it's asked.
    fn together(&mut self, p: PlayerId, prompt: &str) -> bool {
        let other = prompt.split_once(" If you don't, ");
        if prompt.starts_with("Pay ") || !other.is_some_and(|(_, o)| o.contains(" unless you ")) {
            return false;
        }
        let known = self
            .together
            .iter()
            .find(|(q, t, _)| *q == p && t == prompt);
        if let Some((.., so)) = known {
            return *so;
        }
        let mut q = self.queue(p, Which::Choices).iter();
        let mut so = true;
        while let Some(s) = q.next() {
            so &= *s != Say::Yes || matches!(q.next(), Some(Say::Yes | Say::No));
        }
        self.together.push((p, prompt.to_string(), so));
        so
    }

    /// Questions the scenario answers in parts other engines ask about one by one.
    fn in_parts(
        &mut self,
        g: &Game,
        p: PlayerId,
        src: Option<ObjectId>,
        prompt: &str,
    ) -> Option<bool> {
        if let Some((_, _, a)) = self.decided.take().filter(|(q, s, _)| (*q, *s) == (p, src)) {
            return Some(a);
        }
        let said = self.said(p);
        // "Sacrifice a permanent? If you don't, you lose 3 life unless you discard a card":
        // whether to do either, then whether the first.
        if said.len() >= 2 && said[0] && self.together(p, prompt) {
            self.queue(p, Which::Choices).drain(..2);
            self.decided = (!said[1]).then_some((p, src, true));
            return Some(said[1]);
        }
        // "Search your library, hand and/or graveyard": in which of them, one by one.
        let zones = prompt.contains("search your library, hand and/or graveyard");
        if zones && said.len() >= 2 && !said[0] && said[1] {
            self.queue(p, Which::Choices).drain(..2);
            return Some(true);
        }
        // "Counter it unless its controller pays", of several: from the top of the stack.
        let counter = prompt.starts_with("Pay ") && prompt.contains(" If you don't, counter ");
        if let Some(s) = src.filter(|s| counter && self.paying.replace(*s) != Some(*s)) {
            let text = text::printed(g, s).to_lowercase();
            let of = |o: &&ObjectId| **o != s && g.obj(**o).controller == p;
            let n = g.stack.iter().filter(of).count();
            if text.contains("for each spell and ability") && said.len() >= n {
                self.queue(p, Which::Choices)[..n].reverse();
            }
        }
        // The targets of a copy, one by one.
        if prompt == "Choose new targets for the copy?" {
            let chosen = src.and_then(|s| g.obj(s).stack.as_ref()).map(|s| &s.chosen);
            let targets = chosen.into_iter().flatten().flat_map(|m| &m.targets);
            let targets: Vec<Entity> = targets.flatten().copied().collect();
            let n = targets.len();
            if n >= 2 && said.len() >= n && said[..n].contains(&false) {
                self.queue(p, Which::Choices).drain(..n);
                self.retargeting = targets.into_iter().zip(said).collect();
                return Some(self.retargeting.iter().any(|(_, a)| *a));
            }
            // (After whether to order the copies.)
            let q = self.queue(p, Which::Choices);
            if matches!(q[..], [Say::Stop, Say::Yes | Say::No, ..]) {
                q.remove(0);
            }
        }
        None
    }

    /// Which spells to cast of several, in order: each named and then confirmed, the last
    /// one only confirmed.
    fn casts(&mut self, g: &Game, p: PlayerId, from: &[Entity]) -> Option<Vec<Entity>> {
        let mut out: Vec<Entity> = Vec::new();
        while out.len() < from.len() {
            let last = out.len() + 1 == from.len();
            match self.queue(p, Which::Choices).first().cloned() {
                Some(Say::Pick(v)) => {
                    let r = self.resolve(g, &v, from, &out);
                    if r.is_empty() {
                        break;
                    }
                    out.extend(r);
                    self.queue(p, Which::Choices).remove(0);
                    if self.queue(p, Which::Choices).first() == Some(&Say::Yes) {
                        self.queue(p, Which::Choices).remove(0);
                    }
                }
                Some(Say::Yes) if last => {
                    self.queue(p, Which::Choices).remove(0);
                    out.extend(from.iter().find(|e| !out.contains(e)).copied());
                }
                Some(Say::No | Say::Stop) => {
                    self.queue(p, Which::Choices).remove(0);
                    return Some(out);
                }
                _ => break,
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The card named to be discarded, for "{X}, Discard a card with mana value X".
    fn x_of_the_card(&mut self, g: &Game, p: PlayerId, source: ObjectId) -> Option<i64> {
        let text = g.obj(source).chars.rules_text.to_lowercase();
        let Some(Say::Pick(v)) = self.queue(p, Which::Choices).first().cloned() else {
            return None;
        };
        if !text.contains("discard a card with mana value x") {
            return None;
        }
        let hand = g.player(p).hand.iter().map(|o| Entity::Object(*o));
        let card = *self
            .resolve(g, &v, &hand.collect::<Vec<_>>(), &[])
            .first()?;
        card.object().map(|o| g.mana_value_of(o) as i64)
    }

    /// The permission to use, with nothing said about it, where each is for a type of spell:
    /// one for a type the cards the player goes on to cast don't have.
    fn type_to_spare(&self, g: &Game, p: PlayerId, options: &[String]) -> usize {
        let acts = self.players[p.idx()].acts.iter();
        let later = acts
            .filter(|q| q.turn == g.turn.number)
            .filter_map(|q| match &q.act {
                Act::Cast { card, .. } => mtg_engine::card::CardDb::global().get(card),
                _ => None,
            });
        let types: Vec<Vec<String>> = later
            .map(|c| {
                let types = c.faces[0].chars.card_types.iter();
                types.map(|t| t.word().to_string()).collect()
            })
            .collect();
        let needed = |o: &String| {
            let t = o
                .split_once("(as your ")
                .and_then(|(_, t)| t.split_once(" spell)"));
            let t = t.map_or("", |(t, _)| t);
            types.iter().filter(|c| c.iter().any(|x| x == t)).count()
        };
        (0..options.len())
            .min_by_key(|i| needed(&options[*i]))
            .unwrap_or(0)
    }

    /// Takes the mana that left the mana pool of a player who pays by hand from what they say
    /// next.
    pub fn paid(&mut self, g: &Game) {
        for (i, player) in self.players.iter_mut().enumerate() {
            let Some(before) = player.by_hand else {
                continue;
            };
            let now = super::run::pool(g, i as Seat);
            player.by_hand = Some(now);
            let mut spent: Vec<u32> = before
                .iter()
                .zip(now)
                .map(|(b, n)| b.saturating_sub(n))
                .collect();
            while let Some(t) = player.choices.first().and_then(color_said) {
                let other = spent.iter().position(|n| *n > 0);
                let missing = player.instead.iter().position(|o| *o == t);
                match other {
                    _ if spent[t] > 0 => spent[t] -= 1,
                    // (The game doesn't ask which mana pays for what any type could.)
                    Some(o) if now[t] > 0 => {
                        spent[o] -= 1;
                        player.instead.push(o);
                        player.swapped = true;
                    }
                    // (Spent before, when they named this other one.)
                    Some(o) if missing.is_some() => {
                        spent[o] -= 1;
                        player.instead.remove(missing.unwrap_or(0));
                    }
                    _ => break,
                }
                player.choices.remove(0);
            }
        }
    }

    fn answer(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        self.paid(g);
        let strict = self.strict;
        let accepted = self.accepted.take();
        match d {
            // The runner takes the actions itself.
            Decision::Priority { .. } => Answer::Action(mtg_engine::decision::Action::Pass),
            Decision::Mulligan { .. } => Answer::Bool(false),
            Decision::ChooseModes {
                modes,
                min,
                max,
                available,
                ..
            } => {
                let mut picked = Vec::new();
                // (Where a mode chosen before can't be chosen again, by the number among those
                // that are left.)
                let left = source_of(d).is_some_and(|s| {
                    let (t, _) = text::stack_object(g, s);
                    let once = |t: &str| t.contains("hasn't been chosen");
                    once(&t) || once(&g.obj(s).chars.rules_text)
                });
                // (Those left without a target still count.)
                let left_modes: Vec<usize> = match source_of(d) {
                    Some(s) if left => (0..modes.len())
                        .filter(|i| available.contains(i) || not_chosen_yet(g, s, *i))
                        .collect(),
                    _ => vec![],
                };
                while let Some(s) = self.queue(p, Which::Modes).first().cloned() {
                    match s {
                        Say::Number(n) if n >= 1 && n as usize <= modes.len() => {
                            self.queue(p, Which::Modes).remove(0);
                            let n = n as usize - 1;
                            picked.push(match left {
                                true => left_modes.get(n).copied().unwrap_or(n),
                                false => n,
                            });
                        }
                        Say::Stop => {
                            self.queue(p, Which::Modes).remove(0);
                            if picked.is_empty() && *min == 0 {
                                return Answer::Indices(vec![]);
                            }
                            break;
                        }
                        _ => break,
                    }
                    if picked.len() as u32 >= *max {
                        // ("And no more", when there can't be more. After the one mode of
                        // "choose one" it's about the next question.)
                        let q = self.queue(p, Which::Modes);
                        q.drain(..usize::from(*max > 1 && q.first() == Some(&Say::Stop)));
                        break;
                    }
                }
                // ("Trample", of "Choose flying, first strike, trample, or shadow".)
                if picked.is_empty() {
                    if let Some(Say::Pick(v)) = self.queue(p, Which::Choices).first().cloned() {
                        let says = |i: &&usize| {
                            let t = text::plain(&modes[**i], &[]);
                            v.len() == 1 && t == format!("choose {}.", v[0].to_lowercase())
                        };
                        if let Some(i) = available.iter().find(says) {
                            self.queue(p, Which::Choices).remove(0);
                            return Answer::Indices(vec![*i]);
                        }
                    }
                }
                if picked.is_empty() {
                    if (available.len() as u32) > *min {
                        self.note(g, p, "modes not answered".into());
                    }
                    return Answer::Default;
                }
                Answer::Indices(picked)
            }
            // How many counters of each kind, one kind after the other: all of them, if it
            // adds up to that.
            Decision::ChooseNumber { prompt, max, .. }
                if prompt == "Choose how many counters to remove" && self.each(p, *max) =>
            {
                Answer::Number(*max)
            }
            Decision::ChooseX { min, max, .. } | Decision::ChooseNumber { min, max, .. } => {
                let of_a_spell = match d {
                    Decision::ChooseX { source, .. } => {
                        let o = g.obj(*source);
                        o.zone == Zone::Stack && o.kind != ObjKind::StackAbility
                    }
                    _ => false,
                };
                match self.take(g, p, Which::Choices, |s| matches!(s, Say::Number(_))) {
                    Some(Say::Number(n)) => Answer::Number(n),
                    _ => {
                        if min < max {
                            self.note(g, p, format!("number {min}..{max} not answered"));
                        }
                        if let Decision::ChooseX { source, .. } = d {
                            let x = self.x_of_the_card(g, p, *source);
                            if let Some(x) = x.filter(|x| x >= min && x <= max) {
                                return Answer::Number(x);
                            }
                        }
                        // ("Reveal X white cards", "Sacrifice up to three permanents": the
                        // cards are named instead.)
                        let mut cards: Vec<ObjectId> = g.player(p).hand.clone();
                        // (Not casualty X's creature.)
                        if !of_a_spell {
                            let mine = |o: &&ObjectId| g.obj(**o).controller == p;
                            cards.extend(g.battlefield.iter().filter(mine));
                            cards.extend(&g.player(p).graveyard);
                        }
                        let named = |s: &Say| match s {
                            Say::Pick(v) => v
                                .iter()
                                .all(|n| cards.iter().any(|c| is_named(g, &self.labels, *c, n)))
                                .then_some(v.len()),
                            _ => None,
                        };
                        let q = &self.players[p.idx()].choices;
                        let each: Vec<usize> = q.iter().map_while(named).collect();
                        let n = each.iter().sum::<usize>() as i64;
                        if !matches!(d, Decision::ChooseX { .. }) || n <= *min || n > *max {
                            return Answer::Default;
                        }
                        // ("And no more.")
                        if q.get(each.len()) == Some(&Say::Stop) {
                            self.queue(p, Which::Choices).remove(each.len());
                        }
                        Answer::Number(n)
                    }
                }
            }
            Decision::ChooseCastingMethod { card, options } => {
                // "airbend: Roost Seek": the way it's cast, then the face.
                if let Some(c) = &self.players[p.idx()].casting {
                    let face = format!(": {}", c.to_lowercase());
                    let mut of =
                        (0..options.len()).filter(|i| options[*i].to_lowercase().ends_with(&face));
                    if let (Some(i), None) = (of.next(), of.next()) {
                        return Answer::Index(i);
                    }
                }
                // "Foretell {W}": the face whose mana cost less {2} it is.
                let doing = self.players[p.idx()].doing.clone().unwrap_or_default();
                let face = doing.strip_prefix("Foretell ").and_then(|cost| {
                    let def = g.obj(*card).card.clone()?;
                    let is = |o: &String| {
                        let name = o.strip_prefix("foretell: ").unwrap_or("");
                        def.faces.iter().any(|f| {
                            let mut c = f.chars.mana_cost.clone().unwrap_or_default();
                            c.reduce_generic(2);
                            f.chars.name == name && c.to_string() == cost
                        })
                    };
                    options.iter().position(is)
                });
                if let Some(i) = face {
                    return Answer::Index(i);
                }
                match self.option(g, p, Some(*card), options) {
                    Some(i) => Answer::Index(i),
                    None => {
                        self.note(g, p, format!("way to cast not answered: {options:?}"));
                        Answer::Default
                    }
                }
            }
            Decision::ChooseOption {
                source,
                prompt,
                options,
            } => {
                // "{5}{G}: Turn this face-down permanent face up": the cost it is.
                if let (true, Some(s)) = (prompt == "Turn it face up by paying", source) {
                    let doing = self.players[p.idx()].doing.clone().unwrap_or_default();
                    let cost = doing.split_once(": Turn").map_or("", |(c, _)| c.trim());
                    let def = g.obj(*s).card.clone();
                    let own = def.as_ref().and_then(|c| c.front().chars.mana_cost.clone());
                    let mana = own.is_some_and(|c| c.to_string() == cost);
                    let text =
                        def.map_or(String::new(), |c| c.front().chars.rules_text.to_string());
                    let other = !cost.is_empty() && text.contains(cost);
                    if mana != other {
                        return Answer::Index(usize::from(other));
                    }
                }
                // Other engines ask whether to pay 2 life instead of the mana, and a player
                // with nothing said about it does.
                if prompt.starts_with("How will you pay {") {
                    let at = |w: &str| options.iter().position(|o| o.ends_with(w));
                    if let (Some(life), Some(either)) = (at("life"), at("either way")) {
                        let mana = (0..options.len()).find(|i| *i != life && *i != either);
                        let yes_no = |s: &Say| matches!(s, Say::Yes | Say::No);
                        // (K'rrik's life for {B}: only if the next answer is about it.)
                        let next = self.queue(p, Which::Choices).first().is_some_and(yes_no);
                        let phyrexian = prompt.contains("/P}");
                        if !phyrexian && !next {
                            self.note(g, p, format!("option not answered: {prompt} {options:?}"));
                            return Answer::Default;
                        }
                        let said = self.take(g, p, Which::Choices, yes_no);
                        if said.is_none() {
                            self.note(g, p, format!("option not answered: {prompt}"));
                        }
                        return Answer::Index(match said {
                            Some(Say::No) => mana.unwrap_or(either),
                            None if g.player(p).life < 2 || !may_pay_life(g, p, *source) => either,
                            _ => life,
                        });
                    }
                }
                // How much mana of each color, in the order they're listed.
                if prompt == "Choose mana type" && options.len() > 1 {
                    let q = self.queue(p, Which::Choices);
                    let amounts = q.iter().take(options.len());
                    let n = amounts.take_while(|s| matches!(s, Say::Number(_))).count();
                    let some = |s: &Say| matches!(s, Say::Number(x) if *x > 0);
                    if let Some(i) = q[..n].iter().position(some) {
                        if let Say::Number(x) = &mut q[i] {
                            *x -= 1;
                        }
                        if !q[..n].iter().any(some) {
                            // ("And no more", if not all were said.)
                            let stop = n < options.len() && q.get(n) == Some(&Say::Stop);
                            q.drain(..n + usize::from(stop));
                        }
                        return Answer::Index(i);
                    }
                }
                // The scenario sets whether the flip is won, not what is called.
                if prompt.starts_with("Call the coin flip") {
                    return Answer::Index(0);
                }
                // Asked about each in turn by other engines.
                if prompt == "Change which target?" {
                    let q = self.queue(p, Which::Choices);
                    let no = q.iter().take_while(|s| **s == Say::No).count();
                    if no < options.len() && q.get(no) == Some(&Say::Yes) {
                        q.drain(..=no);
                        return Answer::Index(no);
                    }
                }
                if prompt == "Choose mana type" {
                    self.mana_in_any_combination(p, options);
                }
                if prompt == "Choose a kind of counter to remove (cost)" {
                    self.kinds_of_counters(p, options);
                }
                match self.option(g, p, *source, options) {
                    Some(i) => Answer::Index(i),
                    // What the action said already: "Plot {2}{G}", of "Plot for {2}{G}"; the
                    // face of a land to play.
                    None if self.said_with_action(p, options).is_some() => {
                        Answer::Index(self.said_with_action(p, options).unwrap_or(0))
                    }
                    None => {
                        self.note(g, p, format!("option not answered: {prompt} {options:?}"));
                        // (A willing player pays.)
                        let pays = options.iter().position(|o| o.starts_with("Pay "));
                        if let (false, Some(i)) = (strict, pays) {
                            return Answer::Index(i);
                        }
                        if prompt.starts_with("Choose the permission you're using") {
                            return Answer::Index(self.type_to_spare(g, p, options));
                        }
                        if let Some(c) = source.and_then(|s| color_the_deck_needs(g, p, s)) {
                            let i = options.iter().position(|o| o.eq_ignore_ascii_case(c));
                            return i.map_or(Answer::Default, Answer::Index);
                        }
                        Answer::Default
                    }
                }
            }
            // (Other engines tap permanents for mana one by one: the default stands.)
            Decision::ChoosePayment { prompt, .. } => {
                self.note(g, p, format!("payment not answered: {prompt}"));
                Answer::Default
            }
            Decision::ChooseReplacement { options } => match self.option(g, p, None, options) {
                Some(i) => Answer::Index(i),
                None => {
                    if options.iter().any(|o| *o != options[0]) {
                        self.note(g, p, format!("replacement not answered: {options:?}"));
                    }
                    Answer::Default
                }
            },
            Decision::OptionalCost {
                source: spell,
                name,
                repeatable,
                max,
                ..
            } => {
                let yes = |s: &Say| matches!(s, Say::Yes | Say::No);
                if *repeatable {
                    let paying = |s: &Say| yes(s) || matches!(s, Say::Number(_));
                    if !self.queue(p, Which::Choices).first().is_some_and(paying) {
                        self.note(g, p, format!("cost not answered: {name}"));
                    }
                    let mut n = 0;
                    // ("Sacrifice one or more creatures": those named.)
                    if let Some(Say::Pick(v)) = self.queue(p, Which::Choices).first().cloned() {
                        let own = |o: &&ObjectId| g.obj(**o).controller == p;
                        let mine: Vec<Entity> = g
                            .battlefield
                            .iter()
                            .filter(own)
                            .map(|o| Entity::Object(*o))
                            .collect();
                        let named = self.resolve(g, &v, &mine, &[]).len();
                        let some = name.starts_with("sacrifice one or more");
                        if some && named == v.len() && max.is_none_or(|m| named <= m as usize) {
                            return Answer::Number(named as i64);
                        }
                    }
                    while let Some(s) = self.queue(p, Which::Choices).first().cloned() {
                        match s {
                            Say::Yes => n += 1,
                            Say::No => {
                                self.queue(p, Which::Choices).remove(0);
                                break;
                            }
                            Say::Number(x) if n == 0 => {
                                self.queue(p, Which::Choices).remove(0);
                                n = x;
                                break;
                            }
                            _ => break,
                        }
                        self.queue(p, Which::Choices).remove(0);
                        if max.is_some_and(|m| n >= m as i64) {
                            // ("And not again", when it couldn't be.)
                            let q = self.queue(p, Which::Choices);
                            q.drain(..usize::from(q.first() == Some(&Say::No)));
                            break;
                        }
                    }
                    return Answer::Number(n);
                }
                // (Another engine asks about a kicker cost that can't be paid too.)
                let first = self.paying.replace(*spell) != Some(*spell);
                if first && name == "kicker" && self.said(p).len() >= 2 {
                    let costs = mtg_engine::keyword_impls::optional_additional_costs(g, *spell);
                    let mut kickers = costs.iter().filter(|(n, ..)| n == "kicker");
                    let ctx = mtg_engine::eval::Ctx::new(Some(*spell), p);
                    let earlier = kickers.next().map(|(_, c, _)| c);
                    if kickers.next().is_some()
                        && earlier.is_some_and(|c| !g.can_pay_cost(p, c, Some(*spell), &ctx))
                        && self.queue(p, Which::Choices).first() == Some(&Say::No)
                    {
                        self.queue(p, Which::Choices).remove(0);
                    }
                }
                match self.take(g, p, Which::Choices, yes) {
                    Some(s) => Answer::Bool(s == Say::Yes),
                    None => {
                        // Named, as convoke and the like are.
                        let named = self.take(g, p, Which::Choices, |s| {
                            matches!(s, Say::Pick(v) if v.iter().any(|n| name.to_lowercase().starts_with(&n.to_lowercase())))
                        });
                        if named.is_some() {
                            return Answer::Bool(true);
                        }
                        // What is to pay it (casualty's creature, the card to reveal).
                        if let Some(Say::Pick(v)) = self.queue(p, Which::Choices).first() {
                            let v = v.clone();
                            let hand = g.player(p).hand.iter().filter(|_| name == "reveal");
                            let buried = name.contains("from your graveyard");
                            let grave = g.player(p).graveyard.iter().filter(|_| buried);
                            let mine: Vec<Entity> = g
                                .battlefield
                                .iter()
                                .filter(|o| g.obj(**o).controller == p)
                                .chain(hand)
                                .chain(grave)
                                .map(|o| Entity::Object(*o))
                                .collect();
                            if !self.resolve(g, &v, &mine, &[]).is_empty() {
                                return Answer::Bool(true);
                            }
                        }
                        self.note(g, p, format!("cost not answered: {name}"));
                        // (A kicker is paid only by who says so.)
                        Answer::Bool(!strict && name != "kicker")
                    }
                }
            }
            Decision::YesNo { source, prompt } => {
                if engine_only(prompt) {
                    return Answer::Default;
                }
                // The target the copy has already, named as its new one.
                // (With no "yes" or "no" to the question.)
                let said = self.queue(p, Which::Choices).first().cloned();
                let silent = !matches!(said, Some(Say::Yes | Say::No));
                let asked = prompt == "Choose new targets for the copy?" && silent;
                if let (true, Some(c)) = (asked, source) {
                    let chosen = g.obj(*c).stack.iter().flat_map(|s| s.chosen.iter());
                    let now: Vec<Entity> = chosen
                        .flat_map(|c| c.targets.iter().flatten().copied())
                        .collect();
                    if let ([_], Some(Say::Pick(v))) =
                        (&now[..], self.queue(p, Which::Targets).first().cloned())
                    {
                        if v.len() == 1 && self.resolve(g, &v, &now, &[]) == now {
                            self.queue(p, Which::Targets).remove(0);
                            return Answer::Bool(false);
                        }
                    }
                }
                // The permanents the scenario starts with enter as it says, for nothing.
                if g.turn.number == 0 && prompt.contains(" enters tapped") {
                    self.untap = true;
                    return Answer::Bool(false);
                }
                // What happens to who says no, and may be declined too ("Pay {B}? If you
                // don't, counter that spell unless you pay {3}"): other engines ask once.
                let now = (p, *source, g.turn.number, g.turn.step);
                let before = self.declined.take();
                if let Some(a) = self.in_parts(g, p, *source, prompt) {
                    return Answer::Bool(a);
                }
                if before.is_some_and(|(p, s, n, t, q)| (p, s, n, t) == now && q != *prompt) {
                    self.note(g, p, format!("not answered: {prompt}"));
                    return Answer::Bool(false);
                }
                // One question for each miracle ability; scenarios answer for the card.
                let miracle = prompt
                    .strip_prefix("Reveal ")
                    .and_then(|x| x.split_once(" (miracle "));
                if let (Some((name, _)), Some((of, a))) = (miracle, &self.miracle) {
                    if of == name {
                        return Answer::Bool(*a);
                    }
                }
                // "You may choose any number of other creatures that spell could target and pay
                // {2} for each": who names them accepts, and pays for those chosen.
                let named = matches!(self.queue(p, Which::Targets).first(), Some(Say::Pick(_)));
                let choose = prompt.starts_with("Do what you may do? \"")
                    && prompt.contains(" you may choose any number of ");
                let chose = self.chose.take();
                let pay = prompt.starts_with("Pay ") && prompt.contains(" If you do, for each ");
                self.naming = choose && named;
                if self.naming || pay && chose.is_some_and(|(q, o)| (q, Some(o)) == (p, *source)) {
                    return Answer::Bool(true);
                }
                let together = self.together(p, prompt);
                let to_say = self.queue(p, Which::Choices).len();
                let a = self.yes_no(g, p, prompt);
                let said = self.queue(p, Which::Choices).len() < to_say;
                // "Yes" keeps the card a player revealed in a clash on top.
                let a = a != prompt.starts_with("Clash: put the revealed card on the bottom");
                self.miracle = miracle.map(|(name, _)| (name.to_string(), a));
                let question = prompt.trim_end_matches('.').to_string();
                self.accepted = a.then(|| (p, source.filter(|_| said), question));
                let other = prompt.split_once(" If you don't, ");
                let once = |o: &str| match prompt.starts_with("Pay ") {
                    true => o.contains(" unless "),
                    false => o.starts_with("you may ") || together,
                };
                self.declined = (!a && other.is_some_and(|(_, o)| once(o)))
                    .then(|| (p, *source, g.turn.number, g.turn.step, prompt.clone()));
                Answer::Bool(a)
            }
            Decision::ChooseTargets {
                source,
                text,
                candidates,
                min,
                max,
            } => {
                self.targets_asked.push((*source, text.clone()));
                // (None for an earlier "target" that had nothing to choose from: it isn't asked.)
                if self.targeting.replace(*source) != Some(*source)
                    && self.queue(p, Which::Targets).first() == Some(&Say::Stop)
                {
                    let before = match after_another_target(g, *source, text) {
                        true => 1,
                        false => passed_over(g, p, *source, text),
                    };
                    let q = self.queue(p, Which::Targets).iter();
                    let none = q.take_while(|s| **s == Say::Stop).count();
                    let next = self.queue(p, Which::Targets).get(none).cloned();
                    let fits = match next {
                        Some(Say::Pick(n)) => !self.resolve(g, &n, candidates, &[]).is_empty(),
                        _ => false,
                    };
                    if fits && none <= before {
                        self.queue(p, Which::Targets).drain(..none);
                    }
                }
                let old = text.strip_prefix("New target instead of ");
                match old {
                    Some(old) => {
                        // (A target with no other to choose isn't asked about.)
                        let is = |(e, _): &(Entity, bool)| match e {
                            Entity::Object(o) => g.obj(*o).chars.name == *old,
                            Entity::Player(q) => q.to_string() == *old || *q == p && old == "you",
                        };
                        if let Some(i) = self.retargeting.iter().position(is) {
                            let (_, a) = self.retargeting.remove(i);
                            self.retargeting.drain(..i);
                            if !a {
                                return Answer::Entities(vec![]);
                            }
                        }
                    }
                    None => self.retargeting.clear(),
                }
                let got = self.given_targets(g, p, candidates, *max);
                let player = ["player", "opponent", "any target"];
                if player.iter().any(|w| text.contains(w)) {
                    let given = self.players[p.idx()].given.clone();
                    self.protected.extend(given);
                }
                if got.len() as u32 >= *max || (!got.is_empty() && got.len() as u32 >= *min) {
                    return Answer::Entities(got);
                }
                let rest: Vec<Entity> = candidates
                    .iter()
                    .copied()
                    .filter(|c| !got.contains(c))
                    .collect();
                let n = got.len() as u32;
                match self.pick(
                    g,
                    p,
                    &rest,
                    (min.saturating_sub(n), max - n),
                    Which::Targets,
                ) {
                    Some(more) => Answer::Entities(got.into_iter().chain(more).collect()),
                    None => {
                        let said = self.queue(p, Which::Targets).first().and_then(names);
                        let said = said.filter(|n| self.tries && self.are_there(g, n, false));
                        if let Some(n) = said {
                            self.queue(p, Which::Targets).remove(0);
                            let at = format!("T{} {:?}", g.turn.number, g.turn.step);
                            let what = format!("{at} {p}: {n:?} can't be the {text}");
                            self.misfits.push((p, n.join("^"), what.clone()));
                            self.failures.push(what);
                        }
                        if candidates.len() > 1 || *min == 0 {
                            self.note(g, p, format!("target not answered: {text}"));
                        }
                        if got.is_empty() && !strict && !candidates.is_empty() {
                            let best = likely(g, p, d, candidates);
                            // (What is divided goes to as many as it may.)
                            let whose = |e: &Entity| match e {
                                Entity::Object(o) => Some(g.obj(*o).controller),
                                Entity::Player(_) => None,
                            };
                            if text == "targets (divided)" && whose(&best).is_some() {
                                let side = candidates.iter().copied();
                                let side = side.filter(|e| whose(e) == whose(&best));
                                return Answer::Entities(side.take(*max as usize).collect());
                            }
                            return Answer::Entities(vec![best]);
                        }
                        if got.is_empty() {
                            Answer::Default
                        } else {
                            Answer::Entities(got)
                        }
                    }
                }
            }
            Decision::ChooseEntities {
                source,
                prompt,
                candidates,
                min,
                max,
            } => {
                // (Another engine asks for a target here, not for a choice.)
                if prompt == "Choose what the creature is attacking" {
                    let said = self.queue(p, Which::Targets).first().cloned();
                    let named = match &said {
                        Some(Say::Pick(n)) => self.resolve(g, n, candidates, &[]),
                        _ => vec![],
                    };
                    if !named.is_empty() {
                        self.queue(p, Which::Targets).remove(0);
                        return Answer::Entities(named);
                    }
                    if !strict {
                        self.note(g, p, format!("choice not answered: {prompt}"));
                        return Answer::Default;
                    }
                }
                if prompt.starts_with("You may cast any number of spells") {
                    if let Some(v) = self.casts(g, p, candidates) {
                        return Answer::Entities(v);
                    }
                }
                if prompt.starts_with("Cast up to ") && candidates.len() > 1 {
                    if let Some(v) = self.casts(g, p, candidates) {
                        // ("And no more", of a second question about the cards that are left.)
                        if v.len() < candidates.len() && self.said(p).first() == Some(&false) {
                            self.queue(p, Which::Choices).remove(0);
                        }
                        return Answer::Entities(v);
                    }
                }
                // What to keep, where the rest is sacrificed.
                let rest = source.is_some_and(|s| {
                    let t = text::printed(g, s).to_lowercase();
                    t.contains("then sacrifices the rest")
                });
                let given_up = ["Choose permanents to sacrifice", "Choose cards to discard"];
                if rest && given_up.contains(&prompt.as_str()) && min == max {
                    let n = candidates.len() as u32 - *max;
                    if let Some(v) = self.pick(g, p, candidates, (n, n), Which::Choices) {
                        let gone = candidates.iter().filter(|c| !v.contains(c));
                        return Answer::Entities(gone.copied().collect());
                    }
                }
                // The question just answered with yes, asked again for which: "You may cast an
                // instant or sorcery spell from your graveyard."
                let question = prompt.trim_end_matches('.');
                let yes = accepted.filter(|(q, ..)| *q == p);
                let again = yes.as_ref().is_some_and(|(_, _, of)| of == question);
                // (Creatures are tapped for what the mana in the pool doesn't pay.)
                let max = match source {
                    Some(c) if prompt == "Tap creatures to convoke" => {
                        let owed = g.mana_value_of(*c);
                        let pool = match self.players[p.idx()].by_hand {
                            // (Paying by hand, they say first what they pay with mana.)
                            Some(_) => {
                                let mut pool = super::run::pool(g, p.0);
                                let q = self.queue(p, Which::Choices).iter();
                                let paid = q.take_while(|s| {
                                    let left = color_said(s).map(|t| &mut pool[t]);
                                    left.is_some_and(|n| {
                                        let any = *n > 0;
                                        *n = n.saturating_sub(1);
                                        any
                                    })
                                });
                                paid.count() as u32
                            }
                            None => g.player(p).mana_pool.total() as u32,
                        };
                        (*max).min(owed.saturating_sub(pool)).max(1)
                    }
                    _ => *max,
                };
                let named = matches!(self.queue(p, Which::Choices).first(), Some(Say::Pick(_)));
                // (Cards looked for or looked at, which other engines have for targets.)
                let looked = prompt.starts_with("Search:")
                    || prompt.starts_with("Craft: exile materials")
                    || prompt.contains("from among them")
                    || prompt == "Tap creatures to convoke";
                // (A choice the rules ask for, as of what to discard to one's hand size, isn't
                // one the scenario tries something with.)
                if source.is_some() {
                    self.turn_away(g, p, Which::Choices, (candidates, max), looked);
                    let with_targets = match self.queue(p, Which::Choices)[..] {
                        // (Yes, just before; and which comes with the targets.)
                        [] => looked || yes.is_some_and(|(_, of, _)| of == *source),
                        // (Or yes, now.)
                        [Say::Yes] => true,
                        [Say::Yes, ref next, ..] => names(next).is_none(),
                        ref v => looked && !matches!(v[0], Say::No | Say::Stop),
                    };
                    if with_targets {
                        self.turn_away(g, p, Which::Targets, (candidates, max), looked);
                    }
                }
                // ("Exile a card": yes. "From your hand?": yes, or no for the graveyard. Then
                // which.)
                let there: Vec<Entity>;
                let mut candidates = candidates;
                if prompt.contains(" your hand or graveyard") {
                    let q = self.queue(p, Which::Choices);
                    if let [said @ (Say::Yes | Say::No), Say::Pick(n), ..] = &q[..] {
                        let (hand, n) = (matches!(said, Say::Yes), n.clone());
                        let of = |e: &&Entity| match e {
                            Entity::Object(o) => matches!(g.obj(*o).zone, Zone::Hand(_)) == hand,
                            _ => false,
                        };
                        there = candidates.iter().filter(of).copied().collect();
                        if !self.resolve(g, &n, &there, &[]).is_empty() {
                            self.queue(p, Which::Choices).remove(0);
                            candidates = &there;
                        }
                    }
                }
                // ("A card from your hand or the top card of your library": from the hand?)
                if prompt.starts_with("Choose one of them") {
                    let hidden = |e: &&Entity| match e {
                        Entity::Object(o) => matches!(g.obj(*o).zone, Zone::Library(_)),
                        _ => false,
                    };
                    let top: Vec<Entity> = candidates.iter().filter(hidden).copied().collect();
                    if top.len() == 1 && self.said(p).first() == Some(&false) {
                        self.queue(p, Which::Choices).remove(0);
                        return Answer::Entities(top);
                    }
                }
                let target = matches!(self.queue(p, Which::Targets).first(), Some(Say::Pick(_)));
                let naming = std::mem::take(&mut self.naming);
                let first = match (looked || naming) && target {
                    true => Which::Targets,
                    false => Which::Choices,
                };
                // (A yes or a no isn't about which creatures to tap.)
                let next = self.queue(p, Which::Choices).first();
                let taps =
                    prompt == "Tap creatures to convoke" || prompt == "Tap artifacts to improvise";
                let other = taps && matches!(next, Some(Say::Yes | Say::No));
                let which = match other {
                    true => None,
                    false => self.pick_which(g, p, candidates, (*min, max), first, again, prompt),
                };
                match which {
                    Some(v) => {
                        // ("That one", "yes": and then what the spell itself asks.)
                        let yes_no = |s: &Say| matches!(s, Say::Yes | Say::No);
                        let q = self.queue(p, Which::Choices);
                        if named
                            && !v.is_empty()
                            && prompt.starts_with("You may cast")
                            && q.first() == Some(&Say::Yes)
                            && q.get(1).is_some_and(yes_no)
                        {
                            q.remove(0);
                        }
                        self.chose = source.filter(|_| !v.is_empty()).map(|o| (p, o));
                        Answer::Entities(v)
                    }
                    None => {
                        let same = candidates.iter().all(|c| match (c, candidates[0]) {
                            (Entity::Object(a), Entity::Object(b)) => {
                                g.obj(*a).chars.name == g.obj(b).chars.name
                            }
                            _ => false,
                        });
                        if (candidates.len() as u32 > *min && !same) || *min == 0 {
                            self.note(g, p, format!("choice not answered: {prompt}"));
                        }
                        // (Of several cards to find, by name, the one the scenario names.)
                        let another =
                            target && self.queue(p, Which::Targets).get(1) == Some(&Say::Stop);
                        if *min == 0 && another && prompt.starts_with("Search: choose up to one ") {
                            return Answer::Entities(vec![]);
                        }
                        // A player who looks for cards takes all that they may.
                        if !strict && *min == 0 && prompt.starts_with("Search: choose up to ") {
                            let v = candidates.iter().take(max as usize);
                            return Answer::Entities(v.copied().collect());
                        }
                        // They sacrifice what is worth least.
                        if !strict && prompt == "Choose permanents to sacrifice (cost)" && *min == 1
                        {
                            let value = |e: &&Entity| e.object().map_or(0, |o| g.mana_value_of(o));
                            let least = candidates.iter().min_by_key(value);
                            return Answer::Entities(least.into_iter().copied().collect());
                        }
                        // Paying less mana with cards isn't what a player gains by.
                        let free = prompt.contains("without paying");
                        let pays =
                            taps || prompt.contains("delve") || prompt.contains("cost") && !free;
                        if !strict && prompt.starts_with("Untap up to ") {
                            let mine = |e: &&Entity| match e {
                                Entity::Object(o) => g.obj(*o).controller == p,
                                _ => false,
                            };
                            let v = candidates.iter().filter(mine).take(max as usize);
                            return Answer::Entities(v.copied().collect());
                        }
                        if *min == 0 && !strict && prompt == "Choose an object to copy" {
                            let best = best_to_copy(g, candidates);
                            return Answer::Entities(best.into_iter().collect());
                        }
                        if *min == 0 && !strict && !pays && !candidates.is_empty() {
                            return Answer::Entities(vec![candidates[0]]);
                        }
                        Answer::Default
                    }
                }
            }
            Decision::PutOnBottom { .. } => Answer::Default,
            Decision::NameCard { .. } => {
                match self.take(g, p, Which::Choices, |s| matches!(s, Say::Pick(_))) {
                    Some(Say::Pick(v)) => Answer::Text(v.join(" // ")),
                    _ => {
                        self.note(g, p, "card name not answered".into());
                        Answer::Default
                    }
                }
            }
            Decision::Divide {
                source,
                total,
                recipients,
                min_each,
            } => {
                let amounts = std::mem::take(&mut self.players[p.idx()].amounts);
                let v: Vec<i64> = recipients
                    .iter()
                    .map(|r| {
                        amounts
                            .iter()
                            .filter(|(e, _)| e == r)
                            .map(|(_, n)| *n as i64)
                            .sum()
                    })
                    .collect();
                // (Each has its amount: what doesn't add up is an answer that doesn't fit.)
                let each = |r| amounts.iter().any(|(e, _)| e == r);
                if v.iter().sum::<i64>() == *total as i64 || recipients.iter().all(each) {
                    return Answer::Numbers(v);
                }
                if let Some(v) = self.numbers(p, recipients.len(), *total) {
                    return Answer::Numbers(v);
                }
                if recipients.len() > 1 {
                    self.note(g, p, "division not answered".into());
                }
                let damage = text::stack_object(g, *source).0.contains("damage");
                if strict || !damage || recipients.len() < 2 {
                    return Answer::Default;
                }
                // Lethal damage to each in turn, as far as it goes.
                let mut v = vec![*min_each as i64; recipients.len()];
                let mut left = *total as i64 - v.iter().sum::<i64>();
                for (i, r) in recipients.iter().enumerate() {
                    let more = (lethal(g, *r, None) - v[i]).clamp(0, left.max(0));
                    v[i] += more;
                    left -= more;
                }
                v[0] += left;
                Answer::Numbers(v)
            }
            Decision::AssignCombatDamage {
                creature,
                recipients,
                amount,
                ..
            } => match self
                .numbers(p, recipients.len(), *amount)
                .or_else(|| self.numbers_but_last(p, recipients.len(), *amount))
            {
                Some(v) => Answer::Numbers(v),
                None => {
                    if recipients.len() > 1 {
                        self.note(g, p, "combat damage not answered".into());
                    }
                    // Lethal damage to each blocker in turn, whatever else is dealt to it,
                    // and the rest to the player with trample, otherwise to the first.
                    let mut left = *amount as i64;
                    let each = recipients.iter().map(|r| {
                        let n = match r {
                            Entity::Object(_) => lethal(g, *r, Some(*creature)).clamp(0, left),
                            Entity::Player(_) => left,
                        };
                        left -= n;
                        n
                    });
                    let mut v: Vec<i64> = each.collect();
                    if let Some(first) = v.first_mut() {
                        *first += left;
                    }
                    if recipients
                        .iter()
                        .all(|r| matches!(r, Entity::Object(_)) && is_creature(g, *r))
                        || matches!(recipients.last(), Some(Entity::Player(_)))
                    {
                        return Answer::Numbers(v);
                    }
                    Answer::Default
                }
            },
            Decision::Order { prompt, .. } if engine_only(prompt) => Answer::Default,
            Decision::Order { prompt, items } if prompt == "Order to play the cards" => {
                self.which_to_play(p, items)
            }
            Decision::Order { prompt, items } => {
                let mut order: Vec<usize> = Vec::new();
                let mut i = 0;
                // (Word for word before what means the same. "This permanent": a keyword's.)
                let literal = |w: &str, t: &String| {
                    let said = t.split_once(": ").map_or(t.as_str(), |(_, x)| x);
                    let keyword = w.contains("this permanent") && !said.contains(' ');
                    keyword || said.to_lowercase().starts_with(&w.to_lowercase())
                };
                while let Some(s) = self.queue(p, Which::Choices).get(i).cloned() {
                    let Say::Pick(v) = &s else {
                        if order.is_empty() {
                            i += 1;
                            continue;
                        }
                        break;
                    };
                    let found: Vec<usize> = v
                        .iter()
                        .filter_map(|w| {
                            let left = |k: &usize| !order.contains(k);
                            let mut left = (0..items.len()).filter(left);
                            let exact = left.clone().find(|k| literal(w, &items[*k]));
                            exact.or_else(|| left.find(|k| order_item_fits(w, &items[*k])))
                        })
                        .collect();
                    if found.is_empty() {
                        if order.is_empty() {
                            i += 1;
                            continue;
                        }
                        break;
                    }
                    for f in found {
                        if !order.contains(&f) {
                            order.push(f);
                        }
                    }
                    self.queue(p, Which::Choices).remove(i);
                    if order.len() + 1 >= items.len() {
                        break;
                    }
                }
                if order.is_empty() {
                    if items.iter().any(|x| *x != items[0]) {
                        self.note(g, p, format!("order not answered: {prompt} {items:?}"));
                    }
                    return Answer::Default;
                }
                // (One of several of the same text speaks for those the answers don't name.)
                for k in 0..items.len() {
                    if !order.contains(&k) {
                        let same = |o: &usize| items[*o] == items[k];
                        let at = order.iter().rposition(same).map_or(order.len(), |i| i + 1);
                        order.insert(at, k);
                    }
                }
                // The answers say which is put first; the last one ends on top.
                if prompt.contains("top first") || prompt.contains("first on top") {
                    order.reverse();
                }
                Answer::Indices(order)
            }
            Decision::Scry { cards } | Decision::Surveil { cards } => {
                let from: Vec<Entity> = cards.iter().map(|c| Entity::Object(*c)).collect();
                let n = from.len() as u32;
                // (One answer names all the cards to put away.)
                let targets = self.queue(p, Which::Targets).clone();
                let named = targets.iter().enumerate().find_map(|(i, s)| match s {
                    Say::Stop if i == 0 => Some((i, vec![])),
                    Say::Pick(v) => Some((i, self.resolve(g, v, &from, &[])))
                        .filter(|(_, v)| !v.is_empty() && v.len() as u32 <= n),
                    _ => None,
                });
                if let Some((i, _)) = named {
                    self.queue(p, Which::Targets).remove(i);
                }
                // (A "yes" or "no" isn't about which cards.)
                let of_cards = |s: &Say| !matches!(s, Say::Yes | Say::No);
                let said = self.queue(p, Which::Choices).first().is_some_and(of_cards);
                let away = named
                    .map(|(_, v)| v)
                    .or_else(|| match said {
                        true => self.pick(g, p, &from, (0, n), Which::Choices),
                        false => None,
                    })
                    .unwrap_or_else(|| {
                        self.note(g, p, "scry or surveil not answered".into());
                        vec![]
                    });
                let (away, mut top): (Vec<ObjectId>, Vec<ObjectId>) = cards
                    .iter()
                    .copied()
                    .partition(|c| away.contains(&Entity::Object(*c)));
                // Cards are put on the bottom, then those on top, one by one as chosen.
                let mut away = away;
                if matches!(d, Decision::Scry { .. }) {
                    self.one_by_one(g, p, &mut away);
                }
                self.one_by_one(g, p, &mut top);
                Answer::Split(top, away)
            }
            Decision::DeclareAttackers { options } => self.attackers(g, p, options),
            Decision::DeclareBlockers { options } => self.blockers(g, p, options),
        }
    }

    /// Puts cards going to the top (or the bottom) of a library in the order the player's
    /// answers, if any, choose them one by one: the last one ends on top (or at the very
    /// bottom), the first of an arrangement.
    fn one_by_one(&mut self, g: &Game, p: PlayerId, cards: &mut Vec<ObjectId>) {
        let from: Vec<Entity> = cards.iter().map(|c| Entity::Object(*c)).collect();
        let names = |s: &Say| matches!(s, Say::Pick(_));
        if cards.len() < 2 || !self.queue(p, Which::Choices).iter().any(names) {
            return;
        }
        // (The last one needs no answer.)
        let Some(v) = self.pick(g, p, &from, (0, from.len() as u32 - 1), Which::Choices) else {
            return;
        };
        let mut order: Vec<ObjectId> = v
            .iter()
            .filter_map(|e| match e {
                Entity::Object(o) => Some(*o),
                _ => None,
            })
            .collect();
        order.extend(cards.iter().filter(|c| !v.contains(&Entity::Object(**c))));
        order.reverse();
        *cards = order;
    }

    /// Whether the next answers are numbers, more than one, that add up to `total`: they're
    /// taken.
    fn each(&mut self, p: PlayerId, total: i64) -> bool {
        let q = self.queue(p, Which::Choices);
        let n = q.iter().take_while(|s| matches!(s, Say::Number(_))).count();
        (2..=n).any(|n| self.numbers(p, n, total as u32).is_some())
    }

    /// How many counters of each kind, one kind after the other, in the order another engine
    /// keeps them: the engine asks for the counters one by one.
    fn kinds_of_counters(&mut self, p: PlayerId, options: &[String]) {
        let q = self.queue(p, Which::Choices);
        let n = q.iter().take_while(|s| matches!(s, Say::Number(_))).count();
        if options.len() < 2 || n < options.len() {
            return;
        }
        let mut kinds: Vec<&String> = options.iter().collect();
        kinds.sort_by_key(|k| java_bucket(k));
        let mut one_by_one = Vec::new();
        for (s, kind) in q.drain(..kinds.len()).zip(kinds) {
            let Say::Number(n) = s else { continue };
            one_by_one.extend((0..n).map(|_| Say::Pick(vec![kind.clone()])));
        }
        q.splice(..0, one_by_one);
    }

    /// As many numbers in a row as there are recipients, if they add up to the total.
    fn numbers(&mut self, p: PlayerId, n: usize, total: u32) -> Option<Vec<i64>> {
        let q = self.queue(p, Which::Choices);
        let v: Vec<i64> = q
            .iter()
            .take(n)
            .map_while(|s| match s {
                Say::Number(x) => Some(*x),
                _ => None,
            })
            .collect();
        if v.len() == n && v.iter().sum::<i64>() == total as i64 {
            q.drain(..n);
            return Some(v);
        }
        None
    }

    /// The numbers of all recipients but the last, which gets the rest.
    fn numbers_but_last(&mut self, p: PlayerId, n: usize, total: u32) -> Option<Vec<i64>> {
        let q = self.queue(p, Which::Choices);
        let number = |s: &Say| match s {
            Say::Number(x) => Some(*x),
            _ => None,
        };
        let mut v: Vec<i64> = q.iter().map_while(number).collect();
        let sum: i64 = v.iter().sum();
        if n < 2 || v.len() + 1 != n || sum > total as i64 {
            return None;
        }
        q.drain(..n - 1);
        v.push(total as i64 - sum);
        Some(v)
    }

    fn attackers(&mut self, g: &Game, p: PlayerId, options: &[(ObjectId, Vec<Entity>)]) -> Answer {
        let turn = g.turn.number;
        let mut out: Vec<(ObjectId, Entity)> = Vec::new();
        let mut keep = Vec::new();
        for q in std::mem::take(&mut self.players[p.idx()].acts) {
            let (attacker, defender) = match &q.act {
                Act::NoAttack if q.turn == turn => continue,
                Act::Attack { attacker, defender } if q.turn == turn => (attacker, defender),
                _ => {
                    keep.push(q);
                    continue;
                }
            };
            let from: Vec<Entity> = options.iter().map(|(o, _)| Entity::Object(*o)).collect();
            let used: Vec<Entity> = out.iter().map(|(o, _)| Entity::Object(*o)).collect();
            // ("Memnite:1" is the second one, whether or not the first attacks too.)
            let mut found = self.resolve(g, std::slice::from_ref(attacker), &from, &[]);
            found.retain(|e| !used.contains(e));
            if found.is_empty() {
                found = self.resolve(g, std::slice::from_ref(attacker), &from, &used);
            }
            let at = found.first().and_then(|e| {
                let (o, targets) = options.iter().find(|(o, _)| Entity::Object(*o) == *e)?;
                let t = targets.iter().find(|t| match defender {
                    None => matches!(t, Entity::Player(_)),
                    Some(Target::Player(s)) => **t == Entity::Player(PlayerId(*s)),
                    Some(Target::Name(n)) => self.entity_is(g, **t, n),
                    _ => false,
                })?;
                Some((*o, *t))
            });
            match at {
                Some(a) => out.push(a),
                None => keep.push(q),
            }
        }
        self.players[p.idx()].acts = keep;
        self.unpaid(g, p, &mut out);
        self.declared = Some(Declared::Attackers(p, out.clone()));
        let mut all = allowed(g, options, out.clone());
        // Creatures that have to attack without being named: whom, as the player's next
        // answers say ("defender for the goaded creature").
        for i in 0..all.len() {
            let a = all[i].0;
            if out.iter().any(|(o, _)| *o == a) {
                continue;
            }
            let Some((_, targets)) = options.iter().find(|(o, _)| *o == a) else {
                continue;
            };
            let Some(Say::Pick(n)) = self.queue(p, Which::Targets).first().cloned() else {
                break;
            };
            let Some(t) = self.resolve(g, &n, targets, &[]).first().copied() else {
                self.turn_away(g, p, Which::Targets, (targets, 1), false);
                break;
            };
            let mut v = all.clone();
            v[i].1 = t;
            if mtg_engine::combat::attack_declaration_legal(g, options, &v) {
                self.queue(p, Which::Targets).remove(0);
                all = v;
            } else {
                self.turn_away(g, p, Which::Targets, (&[], 1), false);
            }
        }
        Answer::Attackers(all)
    }

    /// Attacking for a cost (Ghostly Prison) is declaring it, for the engine; other engines
    /// ask about each creature whether to pay. The ones not paid for don't attack.
    fn unpaid(&mut self, g: &Game, p: PlayerId, out: &mut Vec<(ObjectId, Entity)>) {
        out.retain(|(a, t)| {
            if mtg_engine::combat::required_attack_cost(g, *a, *t).is_none() {
                return true;
            }
            let q = self.queue(p, Which::Choices);
            match q.first() {
                Some(Say::Yes) => {
                    q.remove(0);
                    true
                }
                Some(Say::No) => {
                    q.remove(0);
                    false
                }
                _ => true,
            }
        });
    }

    fn blockers(&mut self, g: &Game, p: PlayerId, options: &[(ObjectId, Vec<ObjectId>)]) -> Answer {
        let turn = g.turn.number;
        let mut out: Vec<(ObjectId, ObjectId)> = Vec::new();
        let mut keep = Vec::new();
        for q in std::mem::take(&mut self.players[p.idx()].acts) {
            let (blocker, attacker) = match &q.act {
                Act::NoBlock if q.turn == turn => continue,
                Act::Block { blocker, attacker } if q.turn == turn => (blocker, attacker),
                _ => {
                    keep.push(q);
                    continue;
                }
            };
            // The same name twice is the same blocker blocking another attacker, or another
            // creature with the name: the first pair not yet declared that can be.
            let can = |b: &ObjectId, a: &ObjectId| {
                options.iter().any(|(o, v)| o == b && v.contains(a)) && !out.contains(&(*b, *a))
            };
            let bs: Vec<Entity> = options.iter().map(|(o, _)| Entity::Object(*o)).collect();
            let mut attackers: Vec<Entity> = Vec::new();
            for (_, v) in options {
                for a in v {
                    if !attackers.contains(&Entity::Object(*a)) {
                        attackers.push(Entity::Object(*a));
                    }
                }
            }
            let a = self.resolve(g, std::slice::from_ref(attacker), &attackers, &[]);
            let unused: Vec<Entity> = bs
                .iter()
                .copied()
                .filter(|e| !out.iter().any(|(b, _)| Entity::Object(*b) == *e))
                .collect();
            let nth = self.resolve(g, std::slice::from_ref(blocker), &bs, &[]);
            let mut b: Vec<Entity> = nth.into_iter().filter(|e| unused.contains(e)).collect();
            b.extend(self.resolve(g, std::slice::from_ref(blocker), &unused, &[]));
            b.extend(self.resolve(g, std::slice::from_ref(blocker), &bs, &[]));
            let pair = b.iter().find_map(|b| match (b, a.first()) {
                (Entity::Object(b), Some(Entity::Object(a))) if can(b, a) => Some((*b, *a)),
                _ => None,
            });
            match pair {
                Some(x) => out.push(x),
                None => keep.push(q),
            }
        }
        self.players[p.idx()].acts = keep;
        self.declared = Some(Declared::Blockers(p, out.clone()));
        Answer::Blockers(allowed_blocks(g, options, out))
    }
}

/// The attack the scenario declares, as other engines take it where the rules don't allow it
/// whole: they refuse the creatures one too many (Crawlspace), and those that have to attack
/// do so without being named. The declaration itself, if neither makes it a legal one.
fn allowed(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    said: Vec<(ObjectId, Entity)>,
) -> Vec<(ObjectId, Entity)> {
    let legal =
        |v: &[(ObjectId, Entity)]| mtg_engine::combat::attack_declaration_legal(g, options, v);
    if legal(&said) {
        return said;
    }
    let reqs = mtg_engine::combat::attack_requirements(g);
    let (_, required) = mtg_engine::combat::best_attack(g, options, &reqs);
    for n in (0..=said.len()).rev() {
        let mut v = said[..n].to_vec();
        if n < said.len() && legal(&v) {
            return v;
        }
        let more = required
            .iter()
            .filter(|(a, _)| said[..n].iter().all(|(b, _)| a != b));
        v.extend(more.copied());
        if legal(&v) {
            return v;
        }
    }
    said
}

/// The same for blocks: the creatures that have to block do so without being named.
fn allowed_blocks(
    g: &Game,
    options: &[(ObjectId, Vec<ObjectId>)],
    said: Vec<(ObjectId, ObjectId)>,
) -> Vec<(ObjectId, ObjectId)> {
    let legal =
        |v: &[(ObjectId, ObjectId)]| mtg_engine::combat::block_declaration_legal(g, options, v);
    if said.is_empty() || legal(&said) {
        return said;
    }
    let reqs = mtg_engine::combat::block_requirements(g, options);
    let (_, required) = mtg_engine::combat::best_blocks(g, options, &reqs);
    let more = required
        .iter()
        .filter(|(a, _)| said.iter().all(|(b, _)| a != b));
    let v: Vec<_> = said.iter().chain(more).copied().collect();
    if legal(&v) {
        return v;
    }
    said
}

/// The mana a colour's name means, as the engine's options write it ("U" for "Blue").
fn mana_letter(name: &str) -> Option<&'static str> {
    let letters = [
        ("white", "W"),
        ("blue", "U"),
        ("black", "B"),
        ("red", "R"),
        ("green", "G"),
        ("colorless", "C"),
    ];
    let is = |(n, _): &&(&str, &str)| n.eq_ignore_ascii_case(name);
    letters.iter().find(is).map(|(_, m)| *m)
}

/// The option that is that mana, of options that are all mana ("W", "U").
fn mana_option(options: &[String], letter: &str) -> Option<usize> {
    let mana = |o: &String| matches!(o.as_str(), "W" | "U" | "B" | "R" | "G" | "C");
    let all = options.iter().all(mana);
    options.iter().position(|o| all && o == letter)
}

#[derive(Clone, Copy, PartialEq)]
enum Which {
    Targets,
    Modes,
    Choices,
}

fn source_of(d: &Decision) -> Option<ObjectId> {
    match d {
        Decision::ChooseModes { source, .. } | Decision::ChooseTargets { source, .. } => {
            Some(*source)
        }
        _ => None,
    }
}

/// The target a player with nothing said about it would choose: an opponent, or something of
/// theirs, for what harms it, and otherwise their own.
fn likely(g: &Game, p: PlayerId, d: &Decision, from: &[Entity]) -> Entity {
    let source = source_of(d);
    let t = source.map_or(String::new(), |s| {
        let (t, _) = text::stack_object(g, s);
        // (Without reminder text: flashback's "Then exile it" does no harm.)
        let printed = text::plain(&g.obj(s).chars.rules_text, &[]);
        format!("{} {printed}", text::plain(&t, &[]))
    });
    let harms = [
        "damage",
        "destroy",
        "exile",
        "discard",
        "loses",
        "mill",
        "sacrifice",
        "/-",
        "tap target",
    ];
    if t.contains("becomes a copy of that card") {
        if let Some(e) = best_to_copy(g, from) {
            return e;
        }
    }
    // ("Target player draws a card and loses 1 life" is for oneself.)
    let harmful = harms.iter().any(|w| t.contains(w)) && !t.contains("target player draws");
    let theirs = |e: &Entity| match e {
        Entity::Player(q) => *q != p,
        Entity::Object(o) => g.obj(*o).controller != p,
    };
    let rank = |e: &&Entity| (theirs(e) == harmful, matches!(e, Entity::Player(_)));
    let mut best = &from[0];
    for e in from {
        if rank(&e) > rank(&best) {
            best = e;
        }
    }
    *best
}

/// Whether the text of the spell or ability `id` has a "target" before `text`, one of its own.
fn after_another_target(g: &Game, id: ObjectId, text: &str) -> bool {
    let of = text::printed(g, id).to_lowercase();
    // By its beginning, as the text may say the rest for several targets at once ("up to one
    // target instant card and/or up to one target sorcery card ... each with ...").
    let mut part = text.to_lowercase();
    while !of.contains(&part) {
        match part.rsplit_once(' ') {
            Some((p, _)) if p.contains("target ") => part = p.to_string(),
            _ => return false,
        }
    }
    let before = of.split_once(&part);
    before.is_some_and(|(b, _)| b.contains("target "))
}

/// After how many opponents who had nothing to choose from a target chosen for each opponent
/// ("... (for P2)") may be asked for: they come before that one in turn order after `p`, and
/// `p` before them where there's one for each player.
fn passed_over(g: &Game, p: PlayerId, source: ObjectId, text: &str) -> usize {
    let of = |q: &PlayerId| text.ends_with(&format!("(for {q})"));
    let each = || {
        text::printed(g, source)
            .to_lowercase()
            .contains("for each player")
            || text::stack_object(g, source)
                .0
                .to_lowercase()
                .contains("for each player")
    };
    if !text.contains("(for P") || of(&p) {
        return 0;
    }
    let n = g.players.len();
    let before = (1..n)
        .map(|k| PlayerId(((p.idx() + k) % n) as u8))
        .filter(|q| g.player(*q).in_game() && g.are_opponents(p, *q))
        .take_while(|q| !of(q))
        .count();
    before + usize::from(each())
}

/// The color a commander that is the chosen one is chosen before the game, with nothing said
/// about it: one of the deck's that its other commanders don't have (CR 903.5c).
fn color_the_deck_needs(g: &Game, p: PlayerId, commander: ObjectId) -> Option<&'static str> {
    use mtg_engine::commander_rules::{color_identity, commanders_identity};
    if g.turn.number > 0 || !g.obj(commander).is_commander {
        return None;
    }
    let have = commanders_identity(g, p)?;
    let deck = g.player(p).library.iter();
    let cards = deck.filter_map(|id| g.obj(*id).card.as_ref());
    let needs = cards.map(|c| color_identity(c)).find_map(|ci| {
        let mut missing = ci.iter().filter(|c| !have.contains(*c));
        missing.next()
    })?;
    Some(needs.word())
}

/// Where a name goes in a small hash map of Java's, which is the order its keys come in.
fn java_bucket(name: &str) -> u32 {
    let step = |h: u32, c: u16| h.wrapping_mul(31).wrapping_add(c as u32);
    let h = name.encode_utf16().fold(0, step);
    (h ^ h >> 16) & 15
}

fn is_creature(g: &Game, e: Entity) -> bool {
    e.object().is_some_and(|o| g.obj(o).is_creature())
}

/// How much damage (dealt by `by`) is lethal to a creature or planeswalker, or takes the
/// loyalty it has; to a player, all of it.
fn lethal(g: &Game, e: Entity, by: Option<ObjectId>) -> i64 {
    let Entity::Object(o) = e else {
        return i64::MAX;
    };
    let o = g.obj(o);
    if !o.is_creature() {
        return o.loyalty() as i64;
    }
    let left = (o.chars.toughness.unwrap_or(0) as i64 - o.damage as i64).max(0);
    let touch = |b: ObjectId| g.obj(b).chars.has_keyword(KeywordKind::Deathtouch);
    match by.is_some_and(touch) {
        true => left.min(1),
        false => left,
    }
}

/// What a player with nothing said about it copies: the first of the greatest mana value, and
/// of those of the greatest power.
fn best_to_copy(g: &Game, from: &[Entity]) -> Option<Entity> {
    let value = |e: &&Entity| {
        e.object().map_or((0, 0), |o| {
            (g.mana_value_of(o), g.obj(o).chars.power.unwrap_or(0))
        })
    };
    from.iter().rev().max_by_key(value).copied()
}

/// Whether mode `i` of the ability `id` on the stack, whose modes can be chosen once each (or
/// once each turn), hasn't been.
fn not_chosen_yet(g: &Game, id: ObjectId, i: usize) -> bool {
    let this_turn = [text::stack_object(g, id).0, text::printed(g, id)]
        .iter()
        .any(|t| t.contains("chosen this turn"));
    let chooser = mtg_engine::ability::ModeChooser::Unchosen { this_turn };
    mtg_engine::modal_history::may_choose(g, (id, None), &chooser, i)
}

/// Whether the player may pay life for that spell or ability they cast or activate.
fn may_pay_life(g: &Game, p: PlayerId, source: Option<ObjectId>) -> bool {
    use mtg_engine::rule_statics::payment::{forbids_life, CostOf};
    let ability = source.is_some_and(|o| g.obj(o).kind == ObjKind::StackAbility);
    let of = if ability {
        CostOf::Ability
    } else {
        CostOf::Spell
    };
    !forbids_life(g, p, Some(of))
}

/// Which of two options accepts what's offered: another cost than the usual one, going under
/// the creature a spell mutates onto.
fn yes_option(options: &[String]) -> usize {
    usize::from(options[0].starts_with("pay the ") || under(options))
}

/// Where a spell mutating onto a creature goes: under it, or on top.
fn under(options: &[String]) -> bool {
    options == ["On top", "Under"]
}

/// Questions about how to do something the rules let the engine ask and other engines
/// settle without asking.
fn engine_only(prompt: &str) -> bool {
    prompt.starts_with("Activate mana abilities to pay")
        || prompt.starts_with("For this spell, spend mana as though")
        || prompt.starts_with("Agree to an intentional draw")
        || prompt.starts_with("Order objects entering the battlefield")
        || prompt.starts_with("Order the cards being put into your graveyard")
        || prompt.contains("timestamp order")
}

/// An item to order is "Name: text", or a card's name.
fn order_item_fits(want: &str, item: &str) -> bool {
    let (name, t) = item.split_once(": ").unwrap_or((item, item));
    let (w, t, n) = (
        text::plain(want, &[name]),
        text::plain(t, &[name]),
        name.to_lowercase(),
    );
    t.starts_with(&w) || n.starts_with(&want.to_lowercase()) || w == "~" || text::fit(&w, &t) >= 20
}

/// The player in a seat.
pub fn seat(p: Seat) -> PlayerId {
    PlayerId(p)
}

/// Which type of mana an answer names, as one pays by hand.
pub(super) fn color_said(s: &Say) -> Option<usize> {
    let words = ["White", "Blue", "Black", "Red", "Green", "Colorless"];
    match s {
        Say::Pick(v) if v.len() == 1 => words.iter().position(|w| v[0] == *w),
        _ => None,
    }
}
