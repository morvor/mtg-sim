//! The agents of a [`Timeline`](super::timeline::Timeline)'s players. Each question with a
//! choice takes its answer from the timeline: what goes with the action being taken, else the
//! player's next entry of that turn and step that answers such a question. A question without
//! one is a failure, as is a refused answer the game would have taken.

use super::ask::{brief, misfit};
use super::exact::{same_word, Names};
use super::run::Loose;
use super::text;
use super::timeline::*;
use super::Step;
use crate::game_guard::Progress;
use mtg_engine::combat;
use mtg_engine::decision::{Agent, Answer, Chance, Decision};
use mtg_engine::eval::Ctx;
use mtg_engine::events::Event;
use mtg_engine::game::Game;
use mtg_engine::object::{ObjKind, StackKind, Zone};
use mtg_engine::special_actions::ManaFrom;
use mtg_engine::types::{Entity, ObjectId, PlayerId};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// A moment of the timeline for a player: turn, step, seat. The two combat damage steps are one.
pub type Key = (u32, Step, usize);

pub fn key(g: &Game, seat: usize) -> Key {
    let step = match g.turn.step {
        Step::FirstStrikeDamage => Step::CombatDamage,
        s => s,
    };
    (g.turn.number, step, seat)
}

/// The action a player is taking, with what they said for it and isn't used yet.
#[derive(Clone, Debug)]
pub struct Doing {
    pub player: usize,
    pub what: String,
    pub left: Choices,
    /// Whether the action's targets are said (one that isn't named has none).
    pub aimed: bool,
    pub refused: bool,
    /// The mana that mana abilities make for it, a letter each, and since which event of which
    /// turn.
    pub made: String,
    pub since: (u32, usize),
}

impl Doing {
    /// The mana said that no mana ability has made for it.
    pub fn not_made(&self, g: &Game) -> Option<String> {
        if self.since.0 != g.turn.number {
            return None;
        }
        let from = self.since.1.min(g.turn_events.len());
        let mut made: Vec<char> = Vec::new();
        for e in g.turn_events[from..].iter().chain(&g.events) {
            if let Event::ManaAbilityAdded { mana, .. } = e {
                made.extend(mana.iter().flat_map(|m| format!("{m:?}").chars().next()));
            }
        }
        let said = self.made.chars();
        let missing: String = said
            .filter(|c| match made.iter().position(|m| m == c) {
                Some(i) => {
                    made.swap_remove(i);
                    false
                }
                None => true,
            })
            .collect();
        (!missing.is_empty()).then_some(missing)
    }
}

#[derive(Clone, Default)]
pub struct State {
    pub names: Names,
    /// The dungeons each player brought, if that is said.
    pub dungeons: Vec<Option<Vec<String>>>,
    pub queues: BTreeMap<Key, Vec<Entry>>,
    pub doing: Option<Doing>,
    /// In an attempt at something refused: why it can't be done.
    pub impossible: Option<String>,
    /// Who is asked now.
    pub asked: usize,
    /// The question that was last answered, if that was with a yes to an offer.
    pub agreed: Option<String>,
    pub failures: Vec<String>,
    pub loose: Vec<(Loose, String)>,
    pub trace: Vec<String>,
    /// A question that only something the format can't say answers.
    pub unread: Option<String>,
    pub mana: Arc<Mutex<ManaFrom>>,
    /// The sources said for payments since the last priority, which must all be used.
    pub sources: Vec<(PlayerId, ObjectId)>,
    /// Whether what was answered begins a payment.
    pub pay: bool,
    /// Whether the entry being compared is of what must be refused.
    pub refusing: bool,
    /// Entries used along with the one that fits, by their places.
    pub also: Vec<usize>,
    /// For each question only this engine asks, the place among its answers of the one to
    /// give (the default, if none is said).
    pub picks: Vec<usize>,
    /// How many answers each such question so far has.
    pub ways: Vec<usize>,
    /// An answer the format has no words for that nobody asked for.
    pub unread_left: Option<String>,
    /// The targets answered since the last priority, by the spell or ability they're of.
    pub targets: Vec<(ObjectId, Vec<Entity>)>,
    /// How many choices the game had changed at the last priority.
    pub changed: u32,
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a question for a target instead of another one begins with.
const ANOTHER_TARGET: &str = "New target instead of ";

/// The question which land to tap for what another player is made to cast.
const LAND_TO_TAP: &str = "Choose a land to tap for mana";

/// The targets of a spell or ability on the stack.
fn current_targets(g: &Game, id: ObjectId) -> Vec<Entity> {
    let chosen = g.obj(id).stack.as_ref().map(|s| &s.chosen);
    let all = chosen.into_iter().flatten().flat_map(|m| &m.targets);
    all.flatten().copied().collect()
}

/// Marks targets that a copy keeps: whether to change each may be asked, or not.
pub const KEPT: &str = "kept: ";

/// The question whether to choose new targets for a copy at all.
const NEW_TARGETS: &str = "Choose new targets for the copy?";

/// The only legal declaration of attackers or blockers.
fn one_declaration(g: &Game, d: &Decision) -> Option<Answer> {
    fn ways<T: Copy>(options: &[(ObjectId, Vec<T>)]) -> Option<Vec<Vec<(ObjectId, T)>>> {
        let mut out: Vec<Vec<(ObjectId, T)>> = vec![vec![]];
        for (id, to) in options {
            let with = out.iter().flat_map(|w| {
                to.iter().map(move |t| {
                    let mut w = w.clone();
                    w.push((*id, *t));
                    w
                })
            });
            let with: Vec<_> = with.collect();
            out.extend(with);
            if out.len() > 2048 {
                return None;
            }
        }
        Some(out)
    }
    match d {
        Decision::DeclareAttackers { options } => {
            let mut v = ways(options)?.into_iter();
            let pays = |(id, to): &(ObjectId, Entity)| {
                let p = g.obj(*id).controller;
                combat::required_attack_cost(g, *id, *to)
                    .is_none_or(|c| g.can_pay_cost(p, &c, Some(*id), &Ctx::new(Some(*id), p)))
            };
            let mut v = v
                .by_ref()
                .filter(|w| combat::attack_declaration_legal(g, options, w) && w.iter().all(pays));
            let one = v.next()?;
            v.next().is_none().then_some(Answer::Attackers(one))
        }
        // (One attacker for each blocker: more is a choice anyway.)
        Decision::DeclareBlockers { options } => {
            let mut v = ways(options)?.into_iter();
            let pays = |(id, to): &(ObjectId, ObjectId)| {
                let p = g.obj(*id).controller;
                combat::block_cost_for(g, *id, &[*to])
                    .is_none_or(|c| g.can_pay_cost(p, &c, Some(*id), &Ctx::new(Some(*id), p)))
            };
            let mut v = v
                .by_ref()
                .filter(|w| combat::block_declaration_legal(g, options, w) && w.iter().all(pays));
            let one = v.next()?;
            v.next().is_none().then_some(Answer::Blockers(one))
        }
        _ => None,
    }
}

/// The answer to a question that asks again for what was agreed to: casting the only spell
/// that an offer is for.
fn confirms(agreed: &str, d: &Decision) -> Option<Answer> {
    let casts = |p: &str| p.contains("cast ") || p.starts_with("Cast ");
    match d {
        Decision::ChooseEntities {
            prompt,
            candidates,
            min: 0,
            max: 1,
            ..
        } if casts(agreed) && casts(prompt) && candidates.len() == 1 => {
            Some(Answer::Entities(candidates.clone()))
        }
        Decision::YesNo { prompt, .. }
            if casts(agreed) && prompt.starts_with("Cast this card without paying") =>
        {
            Some(Answer::Bool(true))
        }
        _ => None,
    }
}

/// What the questions about choosing new targets begin with.
fn retargets(prompt: &str) -> bool {
    prompt == NEW_TARGETS
        || prompt.starts_with("You may choose new targets for ")
        || prompt.starts_with("You may change any targets of ")
}

/// The answers to a question that only this engine asks (the default first), for a scenario
/// that says nothing of it: the order of things that the source of the scenario leaves alone,
/// which cost is paid if that can be seen from what pays it, "tap or untap" of a permanent
/// that is one of the two.
fn ours(d: &Decision) -> Option<Vec<Answer>> {
    let mut v = vec![Answer::Default];
    match d {
        Decision::Order { items, .. } => match items.len() {
            2 => v.push(Answer::Indices(vec![1, 0])),
            3 => {
                let all = [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
                v.extend(all.map(|o| Answer::Indices(o.to_vec())));
            }
            _ => {}
        },
        Decision::ChooseReplacement { options } => {
            v.extend((0..options.len()).map(Answer::Index));
        }
        Decision::ChooseCastingMethod { options, .. } => {
            v.extend((0..options.len()).map(Answer::Index));
        }
        Decision::ChooseOption {
            prompt, options, ..
        } if [
            "How will you pay",
            "permission you're using",
            "Choose an additional cost to pay",
            "Tap or untap ",
            "Pay the activation cost or an alternative cost",
            "Choose what to cast",
            "Choose which spell to cast",
            "Choose the permanent the ability triggers for",
        ]
        .iter()
        .any(|p| prompt.contains(p)) =>
        {
            v.extend((0..options.len()).map(Answer::Index));
        }
        // (Which of several that read the same it was, only what follows tells.)
        Decision::ChooseOption { options, .. } if options.iter().all(|o| *o == options[0]) => {
            v.extend((0..options.len()).map(Answer::Index));
        }
        Decision::ChooseX { min, max, .. } => {
            v.extend((*min..=(*max).min(min + 5)).map(Answer::Number));
        }
        // (The number of those paid says it for all of them.)
        Decision::OptionalCost { name, .. } if name.contains('#') && !name.ends_with("#1") => {
            return Some(vec![Answer::Bool(false)]);
        }
        // (Whether it's paid is seen from what pays the rest.)
        Decision::OptionalCost {
            name,
            repeatable: false,
            ..
        } if name.starts_with("pay ") && name.contains(" life (") => {
            v = vec![Answer::Bool(false), Answer::Bool(true)];
        }
        Decision::ChooseEntities {
            prompt, candidates, ..
        } if prompt.contains("permission you're using") => {
            v = candidates
                .iter()
                .map(|e| Answer::Entities(vec![*e]))
                .collect();
        }
        Decision::YesNo { prompt, .. } if retargets(prompt) => {}
        Decision::YesNo { prompt, .. } if prompt.starts_with("Cast it face down as a ") => {
            v.extend([Answer::Bool(true), Answer::Bool(false)]);
        }
        // (Paying with creatures and cards is said among the sources of mana, but for the only
        // ones there are.)
        Decision::ChooseEntities {
            prompt,
            candidates,
            min: 0,
            max,
            ..
        } if pays_with(prompt) => {
            v = vec![Answer::Entities(vec![])];
            if candidates.len() > 1 && candidates.len() <= *max as usize {
                v.push(Answer::Entities(candidates.clone()));
            }
            let each = candidates.iter().take(6);
            v.extend(each.map(|e| Answer::Entities(vec![*e])));
        }
        _ => return None,
    }
    Some(v)
}

/// Every answer to a question with few: what an answer the format has no words for may be.
fn every_answer(d: &Decision) -> Option<Vec<Answer>> {
    let v: Vec<Answer> = match d {
        Decision::ChooseOption { options, .. } => (0..options.len()).map(Answer::Index).collect(),
        Decision::YesNo { .. }
        | Decision::OptionalCost {
            repeatable: false, ..
        } => vec![Answer::Bool(true), Answer::Bool(false)],
        Decision::ChooseModes {
            available,
            min: 0 | 1,
            max: 1,
            ..
        } => available
            .iter()
            .map(|i| Answer::Indices(vec![*i]))
            .collect(),
        Decision::ChooseEntities {
            candidates,
            min: 1,
            max: 1,
            ..
        } => candidates
            .iter()
            .map(|e| Answer::Entities(vec![*e]))
            .collect(),
        _ => return None,
    };
    (v.len() <= 8).then_some(v)
}

/// The words of a text, "SacrificeFood" being two.
fn words_of(s: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![String::new()];
    let mut small = false;
    for c in s.chars() {
        if !c.is_alphanumeric() || c.is_uppercase() && small {
            out.push(String::new());
        }
        small = c.is_lowercase();
        if c.is_alphanumeric() {
            out.last_mut()
                .into_iter()
                .for_each(|w| w.extend(c.to_lowercase()));
        }
    }
    out.retain(|w| !w.is_empty());
    out
}

/// The type of mana of which this is the word: options are letters.
fn same_letter(options: &[String], word: &str) -> Option<usize> {
    let all = [
        ("white", "W"),
        ("blue", "U"),
        ("black", "B"),
        ("red", "R"),
        ("green", "G"),
        ("colorless", "C"),
    ];
    let l = all.iter().find(|(w, _)| w.eq_ignore_ascii_case(word))?.1;
    options.iter().position(|o| o == l)
}

/// Whether a question is what pays a part of a cost in mana's place.
fn pays_with(prompt: &str) -> bool {
    let p = prompt.to_lowercase();
    let ways = ["convoke", "improvise", "waterbend", "delve"];
    ways.iter().any(|w| p.contains(w))
}

/// Whether an entry says whom a creature attacks, for a question of an effect about that.
fn attacks(d: &Decision, w: &What) -> bool {
    let (What::Do(Move::AttackTarget(_)) | What::Refuse(Move::AttackTarget(_))) = w else {
        return false;
    };
    match d {
        Decision::ChooseEntities { prompt, .. } => prompt.contains(" is attacking"),
        Decision::YesNo { prompt, .. } => prompt.contains("reselect "),
        _ => false,
    }
}

/// Why an answer isn't allowed: also for how what is chosen has to be related, as the
/// question says it.
fn unfit(g: &Game, d: &Decision, a: &Answer) -> Option<&'static str> {
    if let Some(e) = misfit(d, a) {
        return Some(e);
    }
    let (Decision::ChooseEntities { prompt, .. }, Answer::Entities(v)) = (d, a) else {
        return None;
    };
    let v: Vec<_> = v
        .iter()
        .filter_map(|e| e.object())
        .map(|o| g.obj(o))
        .collect();
    let differ = |of: &dyn Fn(&mtg_engine::object::GameObject) -> String| {
        let mut all: Vec<String> = v.iter().map(|o| of(o)).collect();
        all.sort_unstable();
        all.windows(2).all(|w| w[0] != w[1])
    };
    if prompt.contains("with different names") && !differ(&|o| o.chars.name.to_string()) {
        return Some("they don't have different names");
    }
    if prompt.contains("with different powers") && !differ(&|o| format!("{:?}", o.power())) {
        return Some("they don't have different powers");
    }
    let shares = |t: &&str| v.iter().all(|o| o.chars.has_subtype(t));
    let basics = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    if prompt.contains("that share a land type")
        && v.len() > 1
        && !basics.iter().any(|t| shares(&t))
    {
        return Some("they don't share a land type");
    }
    None
}

/// The answer to a question that has only one.
fn one_way(d: &Decision) -> Option<Answer> {
    Some(match d {
        Decision::ChooseTargets {
            candidates, min, ..
        }
        | Decision::ChooseEntities {
            candidates, min, ..
        } if candidates.len() <= *min as usize => Answer::Entities(candidates.clone()),
        Decision::ChooseTargets { max: 0, .. } | Decision::ChooseEntities { max: 0, .. } => {
            Answer::Entities(vec![])
        }
        Decision::ChooseModes {
            available,
            min,
            allow_repeat: false,
            pawprint_budget: None,
            ..
        } if available.len() == *min as usize => Answer::Indices(available.clone()),
        Decision::ChooseX { min, max, .. } | Decision::ChooseNumber { min, max, .. }
            if min == max =>
        {
            Answer::Number(*min)
        }
        Decision::ChooseOption { options, .. } if options.len() == 1 => Answer::Index(0),
        // CR 702.19b: what's lethal comes first.
        Decision::AssignCombatDamage {
            amount,
            recipients,
            lethal,
            trample: true,
            lethal_counting_later: None,
            ..
        } if matches!(recipients.as_slice(), [Entity::Object(_), _])
            && lethal.first().is_some_and(|l| amount <= l) =>
        {
            Answer::Numbers(vec![*amount as i64, 0])
        }
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    Open,
    /// There's one answer only: the timeline may not say it.
    OneWay,
}

/// How an entry answers a question.
enum Fit {
    /// It's about something else.
    No,
    /// It's about this, and the question doesn't allow it.
    Illegal(String),
    /// The answer, and what remains of the entry for the questions after it.
    Yes(Answer, Option<Move>),
}

pub struct ExactPlayer {
    pub seat: usize,
    pub state: Arc<Mutex<State>>,
    pub progress: Arc<Progress>,
}

impl Agent for ExactPlayer {
    fn name(&self) -> &str {
        "timeline"
    }

    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        self.progress.see(g, p);
        let mut s = lock(&self.state);
        let a = s.answer(g, self.seat, d);
        if let (Decision::ChooseTargets { source, text, .. }, Answer::Entities(v)) = (d, &a) {
            if !text.starts_with(ANOTHER_TARGET) {
                s.targets.push((*source, v.clone()));
            }
        }
        let line = format!(
            "T{} {:?} P{} {} -> {}",
            g.turn.number,
            g.turn.step,
            self.seat,
            brief(&format!("{d:?}"), 700),
            brief(&format!("{a:?}"), 200)
        );
        s.trace.push(line);
        a
    }

    fn chance(&mut self, g: &Game, _p: PlayerId, c: &Chance) -> Option<Answer> {
        let mut s = lock(&self.state);
        let a = s.chance(g, c);
        let line = format!(
            "T{} {:?} chance {} -> {a:?}",
            g.turn.number,
            g.turn.step,
            brief(&format!("{c:?}"), 200)
        );
        s.trace.push(line);
        a
    }

    fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
        self.progress.see(g, p);
        let mut s = lock(&self.state);
        // (What a player says where there is one choice only is that choice.)
        let seat = s.speaker(g, self.seat, d);
        let used = s.scheduled(g, seat, d, Ask::OneWay);
        s.forced(g, seat, d);
        let line = format!(
            "T{} {:?} P{} only choice {} (said: {used:?})",
            g.turn.number,
            g.turn.step,
            self.seat,
            brief(&format!("{d:?}"), 300)
        );
        s.trace.push(line);
    }
}

/// The object a question is about.
fn source_of(d: &Decision) -> Option<ObjectId> {
    match d {
        Decision::ChooseModes { source, .. }
        | Decision::ChooseX { source, .. }
        | Decision::OptionalCost { source, .. }
        | Decision::ChooseTargets { source, .. }
        | Decision::Divide { source, .. } => Some(*source),
        Decision::ChooseCastingMethod { card, .. } => Some(*card),
        Decision::YesNo { source, .. }
        | Decision::ChooseEntities { source, .. }
        | Decision::ChooseOption { source, .. }
        | Decision::ChooseNumber { source, .. }
        | Decision::NameCard { source, .. } => *source,
        Decision::AssignCombatDamage { creature, .. } => Some(*creature),
        _ => None,
    }
}

/// The object an ability on the stack is of, or the object itself.
pub(super) fn behind(g: &Game, id: ObjectId) -> ObjectId {
    match g.obj(id).stack.as_ref().map(|s| &s.kind) {
        Some(StackKind::Activated { source, .. } | StackKind::Triggered { source, .. }) => *source,
        _ => id,
    }
}

/// Whether an entry is for a moment its player has priority.
pub fn takes_priority(w: &What) -> bool {
    let (What::Do(m) | What::Refuse(m)) = w else {
        return false;
    };
    matches!(
        m,
        Move::Pass
            | Move::PlayLand(..)
            | Move::Cast(..)
            | Move::Activate(..)
            | Move::ManaAbility(..)
            | Move::Special(..)
    )
}

/// What an entry is about, for telling which question it answers.
fn topic(m: &Move) -> Option<Topic> {
    match m {
        Move::Say(t, _) => Some(*t),
        _ => None,
    }
}

impl State {
    /// Whether this is an attempt at something that must be refused.
    fn trying(&self) -> bool {
        self.doing.as_ref().is_some_and(|d| d.refused)
    }

    fn at(&self, g: &Game) -> String {
        format!("T{} {:?}", g.turn.number, g.turn.step)
    }

    pub fn fail(&mut self, g: &Game, what: String) {
        let at = self.at(g);
        self.failures.push(format!("{at} {what}"));
    }

    /// Whose entries answer a question: with shared team turns a team declares its attacks and
    /// blocks together (CR 805.10), and any of its players may say them.
    fn speaker(&self, g: &Game, me: usize, d: &Decision) -> usize {
        let says = |p: usize| {
            let q = self
                .queues
                .get(&key(g, p))
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            q.iter().any(|e| match (&e.what, d) {
                (What::Do(m) | What::Refuse(m), Decision::DeclareAttackers { .. }) => {
                    matches!(m, Move::Attack(_))
                }
                (What::Do(m) | What::Refuse(m), Decision::DeclareBlockers { .. }) => {
                    matches!(m, Move::Block(_))
                }
                _ => false,
            })
        };
        let team = matches!(
            d,
            Decision::DeclareAttackers { .. } | Decision::DeclareBlockers { .. }
        );
        if !team || !g.config.shared_team_turns || says(me) {
            return me;
        }
        let mates = g.teammates(PlayerId(me as u8));
        let other = mates.iter().map(|p| p.idx()).find(|p| *p != me && says(*p));
        other.unwrap_or(me)
    }

    /// An attack or block that had to be: what was tried before it was made was illegal.
    fn forced(&mut self, g: &Game, me: usize, d: &Decision) {
        let is = |e: &Entry| match (&e.what, d) {
            (What::Do(m), Decision::DeclareAttackers { .. }) => matches!(m, Move::Attack(_)),
            (What::Do(m), Decision::DeclareBlockers { .. }) => matches!(m, Move::Block(_)),
            _ => false,
        };
        let Some(q) = self.queues.get_mut(&key(g, me)) else {
            return;
        };
        if q.iter().filter(|e| is(e)).count() < 2 {
            return;
        }
        q.retain(|e| {
            if is(e) {
                let what = format!("an attack or block that isn't legal: {:?}", e.what);
                self.loose.push((Loose::Answer, brief(&what, 200)));
            }
            !is(e)
        });
    }

    fn answer(&mut self, g: &Game, me: usize, d: &Decision) -> Answer {
        if self.unread.is_some() || self.impossible.is_some() {
            return Answer::Default;
        }
        let me = self.speaker(g, me, d);
        self.asked = me;
        self.compare(g, me, d);
        let agreed = self.agreed.take();
        if let Some(a) = self.of_action(g, me, d) {
            return a;
        }
        // (What can be answered in one way only isn't asked for in the timeline's terms.)
        let only = one_way(d)
            .or_else(|| self.own_dungeon(me, d))
            .or_else(|| one_declaration(g, d));
        let ask = match only {
            Some(_) => Ask::OneWay,
            None => Ask::Open,
        };
        let again = match only {
            None => agreed.and_then(|p| confirms(&p, d)),
            _ => None,
        };
        let ask = match again {
            Some(_) => Ask::OneWay,
            None => ask,
        };
        if let Some(a) = self.scheduled(g, me, d, ask).or(only).or(again) {
            if let (Decision::YesNo { prompt, .. }, Answer::Bool(true)) = (d, &a) {
                self.agreed = Some(prompt.clone());
            }
            return a;
        }
        self.unanswered(g, me, d)
    }

    /// What the timeline says of what this question allows, if it's what comes next there.
    fn compare(&mut self, g: &Game, me: usize, d: &Decision) {
        let k = key(g, me);
        // (Whether to choose at all may be an answer of its own, where it's one question here.)
        let q = self.queues.get(&k).map(Vec::as_slice).unwrap_or(&[]);
        let may = |e: &Entry| matches!(e.what, What::Do(Move::Say(Topic::May, Said::Yes)));
        let i = match d {
            Decision::ChooseEntities { min: 0, .. } => q.iter().take_while(|e| may(e)).count(),
            _ => 0,
        };
        let next = |s: &Self| Some(s.queues.get(&k)?.get(i)?.what.clone());
        let Some(What::Check(Fact::Question(a))) = next(self) else {
            return;
        };
        let Some(same) = self.allows(g, d, &a) else {
            return;
        };
        if let Err(e) = same {
            self.fail(g, e);
        }
        self.queues.get_mut(&k).map(|q| q.remove(i));
        // (The zones looked at with it are of this moment.)
        while let Some(What::Check(f @ Fact::Zone(..))) = next(self) {
            if let Err(e) = super::exact::fact(g, &self.names, &f) {
                self.fail(g, e);
            }
            self.queues.get_mut(&k).map(|q| q.remove(i));
        }
    }

    /// Whether a question allows just what is said of it; `None`: it's of another kind.
    fn allows(&self, g: &Game, d: &Decision, a: &Asked) -> Option<Result<(), String>> {
        let find = |v: &[Ref]| -> Result<Vec<Entity>, String> {
            let mut v = self.picked(g, v)?;
            v.sort_unstable();
            v.dedup();
            Ok(v)
        };
        let compare = |what: &str, want: &[Ref], got: &[Entity]| {
            let want = find(want)?;
            let mut got = got.to_vec();
            got.sort_unstable();
            got.dedup();
            let show = |v: &[Entity]| {
                let v: Vec<String> = v.iter().map(|e| self.names.show(g, *e)).collect();
                v.join(", ")
            };
            match want == got {
                true => Ok(()),
                false => Err(format!(
                    "{what}: expected {}, got {}",
                    show(&want),
                    show(&got)
                )),
            }
        };
        let objects = |v: &[ObjectId]| v.iter().map(|o| Entity::Object(*o)).collect::<Vec<_>>();
        Some(match (d, a) {
            (Decision::ChooseEntities { prompt, .. }, _) if pays_with(prompt) => return None,
            // (To keep the target is no choice of a new one here.)
            (
                Decision::ChooseTargets {
                    source,
                    text,
                    candidates,
                    ..
                },
                Asked::Among { of, .. },
            ) if text.starts_with(ANOTHER_TARGET) => {
                let now = current_targets(g, *source);
                let of_now = |r: &Ref| {
                    let e = self.names.find(g, r);
                    e.is_some_and(|e| now.contains(&e) && !candidates.contains(&e))
                };
                let new: Vec<Ref> = of.iter().filter(|r| !of_now(r)).cloned().collect();
                compare("what may be chosen", &new, candidates)
            }
            (
                Decision::ChooseEntities {
                    candidates,
                    min,
                    max,
                    ..
                }
                | Decision::ChooseTargets {
                    candidates,
                    min,
                    max,
                    ..
                },
                Asked::Among { of, least, most },
            ) => compare("what may be chosen", of, candidates).and_then(|()| {
                let all = candidates.len() as u32;
                let differ = |a: &Option<u32>, b: u32| a.is_some_and(|a| a.min(all) != b.min(all));
                match differ(least, *min) || differ(most, *max) {
                    true => Err(format!(
                        "how many may be chosen: expected {least:?} to {most:?}, got {min} to {max}"
                    )),
                    false => Ok(()),
                }
            }),
            (
                Decision::Scry { cards } | Decision::Surveil { cards },
                Asked::Among {
                    of,
                    least: None,
                    most: None,
                },
            ) => compare("the cards looked at", of, &objects(cards)),
            (
                Decision::ChooseEntities {
                    min: 0, max: 1, ..
                }
                | Decision::YesNo { .. },
                Asked::YesNo,
            ) => Ok(()),
            (
                Decision::ChooseModes {
                    available,
                    min,
                    max,
                    allow_repeat,
                    ..
                },
                Asked::Modes { of, least, most },
            ) => match {
                // (No more than there are, but for those chosen again and again.)
                let all = available.len() as u32;
                let most = if *allow_repeat { *most } else { all.min(*most) };
                available == of && min == least && *max == most
            } {
                true => Ok(()),
                false => Err(format!(
                    "the modes to choose from: expected {least} to {most} of {of:?}, got {min} to {max} of {available:?}"
                )),
            },
            (Decision::DeclareAttackers { options }, Asked::Attackers(v)) => {
                let all: Vec<ObjectId> = options.iter().map(|(id, _)| *id).collect();
                compare("what may attack", v, &objects(&all))
            }
            (Decision::DeclareBlockers { options }, Asked::Blockers(v)) => {
                let who: Vec<Ref> = v.iter().map(|(b, _)| b.clone()).collect();
                let all: Vec<ObjectId> = options.iter().map(|(id, _)| *id).collect();
                compare("what may block", &who, &objects(&all)).and_then(|()| {
                    v.iter().try_for_each(|(b, a)| {
                        let id = self.names.find(g, b);
                        let mut own = options.iter().filter(|(o, _)| id == Some(Entity::Object(*o)));
                        let own = own.next().map_or(vec![], |(_, a)| objects(a));
                        compare(&format!("what {b:?} may block"), a, &own)
                    })
                })
            }
            (
                Decision::ChooseX { min, max, .. } | Decision::ChooseNumber { min, max, .. },
                Asked::Number { least, most },
            ) => match least == min && most.is_none_or(|m| m == *max) {
                true => Ok(()),
                false => Err(format!(
                    "the numbers to choose from: expected {least} to {most:?}, got {min} to {max}"
                )),
            },
            _ => return None,
        })
    }

    /// Which of several answers to give where the scenario doesn't tell them apart.
    pub fn way(&mut self, n: usize, what: String) -> usize {
        self.loose.push((Loose::Question, what));
        self.another_way(n)
    }

    /// Likewise for a doubt of the runner's own.
    pub fn another_way(&mut self, n: usize) -> usize {
        let i = self.picks.get(self.ways.len()).copied().unwrap_or(0);
        self.ways.push(n);
        i.min(n.saturating_sub(1))
    }

    /// The one dungeon the player brought.
    fn own_dungeon(&self, me: usize, d: &Decision) -> Option<Answer> {
        let Decision::ChooseOption { options, .. } = d else {
            return None;
        };
        let own = self.dungeons.get(me)?.as_ref()?;
        let is = |n: &str| own.iter().any(|o| same_word(o, n));
        let all = mtg_engine::dungeons::STANDARD_DUNGEONS;
        if !options.iter().all(|o| all.contains(&o.as_str())) {
            return None;
        }
        let mut v = (0..options.len()).filter(|i| is(&options[*i]));
        let one = v.next()?;
        v.next().is_none().then_some(Answer::Index(one))
    }

    fn unanswered(&mut self, g: &Game, me: usize, d: &Decision) -> Answer {
        // What only this engine asks: the order of things the sources of scenarios don't
        // think matters, and which mana pays for what.
        let what = brief(&format!("{d:?}"), 300);
        if let Some(v) = ours(d) {
            let refused = self.doing.as_ref().is_some_and(|d| d.refused);
            let i = match refused {
                true => 0,
                false => self.way(v.len(), what),
            };
            return v.get(i).cloned().unwrap_or(Answer::Default);
        }
        let k = key(g, me);
        let queue = self.queues.get(&k).map(Vec::as_slice).unwrap_or(&[]);
        let unread = queue.iter().find_map(|e| match &e.what {
            What::Do(Move::Say(_, Said::Unread(p)))
            | What::Refuse(Move::Say(_, Said::Unread(p))) => Some(p.clone()),
            _ => None,
        });
        if let Some(p) = unread {
            // (Something this question may be about: each answer is tried.)
            let refused = self.doing.as_ref().is_some_and(|d| d.refused);
            if let Some(v) = every_answer(d).filter(|_| !refused) {
                let is = |e: &Entry| matches!(&e.what, What::Do(Move::Say(_, Said::Unread(_))));
                if let Some(q) = self.queues.get_mut(&k) {
                    if let Some(i) = q.iter().position(is) {
                        q.remove(i);
                        self.unread_left = Some(format!("answer {p}"));
                        let i = self.way(v.len(), format!("{p}: {what}"));
                        return v.get(i).cloned().unwrap_or(Answer::Default);
                    }
                }
            }
            self.unread = Some(format!("answer {p}"));
            return Answer::Default;
        }
        if let Some(a) = self.doing.as_ref().filter(|a| a.refused) {
            self.impossible = Some(format!("{}: nothing says {what}", a.what));
            return Answer::Default;
        }
        let next = queue.iter().find(|e| !matches!(e.what, What::Check(_)));
        let next = next.map_or("nothing".to_string(), |e| {
            brief(&format!("{:?}", e.what), 160)
        });
        let name = &self.names.players[me];
        self.fail(
            g,
            format!("{name} is asked {what}; the scenario says {next}"),
        );
        Answer::Default
    }

    /// The answer among what goes with the action being taken.
    fn of_action(&mut self, g: &Game, me: usize, d: &Decision) -> Option<Answer> {
        let mut doing = self.doing.take()?;
        let mut a = match doing.player == me {
            true => self.of_choices(g, &mut doing.left, d),
            false => None,
        };
        if let Decision::ChooseTargets { source, min: 0, .. } = d {
            let triggered = matches!(
                g.obj(*source).stack.as_ref().map(|s| &s.kind),
                Some(StackKind::Triggered { .. })
            );
            if a.is_none() && doing.aimed && doing.player == me && !triggered {
                a = Some(Ok(Answer::Entities(vec![])));
            }
        }
        let refused = doing.refused;
        let what = doing.what.clone();
        self.doing = Some(doing);
        match a? {
            Ok(a) => Some(a),
            Err(e) => {
                if refused {
                    self.impossible = Some(e);
                } else {
                    self.fail(g, format!("{what}: {e}"));
                }
                Some(Answer::Default)
            }
        }
    }

    fn of_choices(
        &mut self,
        g: &Game,
        c: &mut Choices,
        d: &Decision,
    ) -> Option<Result<Answer, String>> {
        let fits = |a: Answer| match misfit(d, &a) {
            None => Ok(a),
            Some(e) => Err(format!("{e}: {}", brief(&format!("{a:?} for {d:?}"), 300))),
        };
        match d {
            Decision::ChooseTargets {
                text,
                candidates,
                min,
                max,
                ..
            } => {
                if let Some(t) = &mut c.targets {
                    let all: Vec<Option<Entity>> =
                        t.iter().map(|r| self.names.find(g, r)).collect();
                    // As many as this question takes; the others are for the next one.
                    let n = all
                        .iter()
                        .take(*max as usize)
                        .take_while(|e| e.is_some_and(|e| candidates.contains(&e)))
                        .count();
                    if n < *min as usize || n < all.len() && n == 0 && *min == 0 && *max > 0 {
                        return Some(Err(format!(
                            "can't target {:?} ({})",
                            t.get(n).or(t.first()),
                            brief(text, 80)
                        )));
                    }
                    t.drain(..n);
                    if t.is_empty() {
                        c.targets = None;
                    }
                    let e = all.into_iter().take(n).flatten().collect();
                    return Some(fits(Answer::Entities(e)));
                }
                if c.slots.is_empty() {
                    return None;
                }
                c.slots = self.one_by_one(g, &c.slots, d);
                Some(match self.slot(g, &c.slots, d) {
                    Ok(n) => {
                        let mut e = Vec::new();
                        for i in n.into_iter().rev() {
                            let (_, r) = c.slots.remove(i);
                            e.splice(0..0, r.iter().filter_map(|r| self.names.find(g, r)));
                        }
                        fits(Answer::Entities(e))
                    }
                    // (Targets that have to be those aren't always said.)
                    Err(_) if one_way(d).is_some() => return None,
                    Err(e) => Err(e),
                })
            }
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if pays_with(prompt) => {
                // (A creature that makes mana does that.)
                let makes = |id: ObjectId| {
                    let a = &g.obj(id).chars.abilities;
                    a.iter().any(|a| a.is_mana_ability())
                };
                let v: Vec<ObjectId> = self
                    .sources
                    .iter()
                    .map(|(_, id)| *id)
                    .filter(|id| candidates.contains(&Entity::Object(*id)) && !makes(*id))
                    .collect();
                if v.is_empty() {
                    return None;
                }
                self.sources.retain(|(_, id)| !v.contains(id));
                Some(fits(Answer::Entities(
                    v.into_iter().map(Entity::Object).collect(),
                )))
            }
            Decision::ChooseModes { .. } => {
                let m = c.modes.take()?;
                Some(fits(Answer::Indices(m)))
            }
            Decision::ChooseX { .. } => {
                let x = c.x.take()?;
                Some(fits(Answer::Number(x)))
            }
            // (As often as the X said for it.)
            Decision::OptionalCost {
                name,
                repeatable: true,
                ..
            } if name.contains("one or more") => {
                let x = c.x.take()?;
                Some(fits(Answer::Number(x)))
            }
            Decision::ChooseCastingMethod { options, .. } => {
                let way = c.way.take()?;
                let i = options.iter().position(|o| {
                    let o = o.to_lowercase();
                    match way.is_empty() {
                        true => o.contains("mana cost"),
                        false => o.contains(&way),
                    }
                })?;
                Some(fits(Answer::Index(i)))
            }
            Decision::ChooseOption {
                prompt, options, ..
            } if prompt.starts_with("Turn it face up by paying") => {
                let way = c.way.take()?;
                let mana = matches!(way.as_str(), "manifest" | "cloak");
                let is = |o: &String| o.contains("mana cost") == mana;
                Some(fits(Answer::Index(options.iter().position(is)?)))
            }
            Decision::ChooseOption { options, .. }
                if c.face
                    .as_ref()
                    .is_some_and(|f| options.iter().any(|o| same_word(o, f))) =>
            {
                let f = c.face.take()?;
                Some(fits(Answer::Index(
                    options.iter().position(|o| same_word(o, &f))?,
                )))
            }
            Decision::ChooseOption { options, .. } => {
                // (A group for each ability, empty where there's no choice of mana.)
                let empty = c.yields.iter().take_while(|y| y.is_empty()).count();
                if empty > 0 && empty == c.yields.len() {
                    // (The mana of no mana: any will do.)
                    return mana_option(options, "G").map(|i| Ok(Answer::Index(i)));
                }
                c.yields.drain(..empty);
                let one = c.yields.first()?.chars().next()?;
                let i = mana_option(options, &one.to_string())?;
                let y = &mut c.yields[0];
                y.remove(0);
                if y.is_empty() {
                    c.yields.remove(0);
                }
                Some(fits(Answer::Index(i)))
            }
            _ => None,
        }
    }

    /// Whether something on the stack doesn't have the targets chosen for it, as those didn't
    /// go together or others had to be chosen (CR 601.2c), or another choice of several things
    /// was changed by the game for such a reason.
    pub fn not_aimed(&mut self, g: &Game) -> Option<String> {
        let all = std::mem::take(&mut self.targets);
        let n = g.special.choices_changed;
        if std::mem::replace(&mut self.changed, n) < n {
            return Some("what was chosen together isn't legal together".into());
        }
        for (id, said) in all {
            if !g.stack.contains(&id) {
                continue;
            }
            let Some(s) = g.obj(id).stack.as_ref() else {
                continue;
            };
            let now: Vec<Entity> = {
                let all = s.chosen.iter().flat_map(|m| &m.targets);
                all.flatten().copied().collect()
            };
            if let Some(e) = said.iter().find(|e| !now.contains(e)) {
                let e = self.names.show(g, *e);
                return Some(format!("{e} can't be a target along with the others"));
            }
        }
        None
    }

    /// The named targets, those of one name that are asked for one after the other
    /// ("target player and another target player") apart.
    fn one_by_one(
        &self,
        g: &Game,
        slots: &[(String, Vec<Ref>)],
        d: &Decision,
    ) -> Vec<(String, Vec<Ref>)> {
        let mut out = slots.to_vec();
        let Decision::ChooseTargets {
            candidates, max, ..
        } = d
        else {
            return out;
        };
        // (Too many may be just what is refused.)
        if self.refusing {
            return out;
        }
        let max = *max as usize;
        let can = |r: &Ref| {
            let e = self.names.find(g, r);
            e.is_some_and(|e| candidates.contains(&e))
        };
        let fits = |r: &[Ref]| max > 0 && r.len() > max && r[..max].iter().all(can);
        if out.iter().any(|(_, r)| r.len() <= max && r.iter().all(can)) {
            return out;
        }
        if let Some(i) = out.iter().position(|(_, r)| fits(r)) {
            let rest = out[i].1.split_off(max);
            let name = out[i].0.clone();
            out.insert(i + 1, (name, rest));
        }
        out
    }

    /// Which of the named targets a question asks for (several, if it asks for all at once).
    fn slot(
        &mut self,
        g: &Game,
        slots: &[(String, Vec<Ref>)],
        d: &Decision,
    ) -> Result<Vec<usize>, String> {
        let Decision::ChooseTargets {
            text,
            candidates,
            min,
            max,
            ..
        } = d
        else {
            return Err("no targets are asked for".into());
        };
        let could: Vec<usize> = (0..slots.len())
            .filter(|i| {
                let (name, r) = &slots[*i];
                // ("target#player2": what that player has.)
                let seat = name
                    .rsplit_once("#player")
                    .and_then(|(_, n)| n.parse::<u8>().ok());
                let theirs = |r: &Ref| match (seat, self.names.find(g, r)) {
                    (Some(p), Some(Entity::Object(o))) => g.obj(o).controller == PlayerId(p),
                    _ => true,
                };
                r.iter().all(theirs)
                    && r.len() >= *min as usize
                    && r.len() <= *max as usize
                    && r.iter().all(|r| {
                        self.names
                            .find(g, r)
                            .is_some_and(|e| candidates.contains(&e))
                    })
            })
            .collect();
        match could.as_slice() {
            [] => {
                let can = |r: &Ref| {
                    let e = self.names.find(g, r);
                    e.is_some_and(|e| candidates.contains(&e))
                };
                let mut all: Vec<usize> = Vec::new();
                let mut n = 0;
                for (i, (_, r)) in slots.iter().enumerate() {
                    if n + r.len() <= *max as usize && r.iter().all(can) {
                        all.push(i);
                        n += r.len();
                    }
                }
                if all.len() > 1 && n >= *min as usize {
                    return Ok(all);
                }
                return Err(format!("can't target {:?} ({})", slots[0], brief(text, 80)));
            }
            [i] => return Ok(vec![*i]),
            _ => {}
        }
        // (A question for each player: "(for P2)".)
        let seat = text
            .rsplit_once("(for P")
            .and_then(|(_, n)| n.strip_suffix(')'));
        if let Some(n) = seat {
            let end = format!("#player{n}");
            if let Some(i) = could.iter().find(|i| slots[**i].0.ends_with(&end)) {
                return Ok(vec![*i]);
            }
        }
        // Several could be meant: the one with a number, else the one whose name says what the
        // text does.
        let ordinal = |n: &str| {
            let n = n.to_lowercase();
            let digits: String = n.chars().filter(char::is_ascii_digit).collect();
            let words = ["first", "second", "third", "fourth", "fifth"];
            let word = words.iter().position(|w| n.contains(w));
            word.map(|i| i as u32 + 1).or(digits.parse().ok())
        };
        let nth: Vec<Option<u32>> = could.iter().map(|i| ordinal(&slots[*i].0)).collect();
        if nth.iter().all(Option::is_some) && nth.iter().any(|n| n != &nth[0]) {
            let first = could.iter().zip(&nth).min_by_key(|(_, n)| **n);
            if let Some((i, _)) = first {
                return Ok(vec![*i]);
            }
        }
        let t = text.to_lowercase();
        let fits: Vec<usize> = could
            .iter()
            .copied()
            .filter(|i| slot_says(&slots[*i].0, &t))
            .collect();
        let names: Vec<&str> = could.iter().map(|i| slots[*i].0.as_str()).collect();
        let what = format!("which of {names:?} is {t:?}?");
        match fits.as_slice() {
            // (The name may be of what another of them is for.)
            [i] => {
                let others: Vec<usize> = could.iter().copied().filter(|j| j != i).collect();
                let n = self.another_way(could.len());
                if n > 0 {
                    self.loose.push((Loose::Question, what));
                }
                Ok(vec![*n
                    .checked_sub(1)
                    .and_then(|n| others.get(n))
                    .unwrap_or(i)])
            }
            _ => {
                let i = self.way(could.len(), what);
                Ok(vec![could[i]])
            }
        }
    }

    /// Takes the answer of the first entry of the moment that fits: one for this source, then
    /// one for no source in particular.
    fn scheduled(&mut self, g: &Game, me: usize, d: &Decision, ask: Ask) -> Option<Answer> {
        let k = key(g, me);
        let required = ask == Ask::Open;
        let about = self.about(g, d);
        let mut refused: Option<Option<Topic>> = None;
        let mut illegal: Vec<String> = Vec::new();
        // (An attack or block that isn't legal, then declared anew: CR 733.1.)
        let mut tried: Vec<usize> = Vec::new();
        'again: loop {
            let q = self.queues.get(&k).map(Vec::as_slice).unwrap_or(&[]);
            // (Before the player's next action, if this may be no question of the timeline's.)
            let next = q.iter().position(|e| takes_priority(&e.what));
            let n = next.filter(|_| !required).unwrap_or(q.len());
            for own in [true, false] {
                for i in 0..n {
                    let e = self.queues[&k][i].clone();
                    match &e.source {
                        Some(r) if own => {
                            let is = |r: &Ref| {
                                let e = self.names.find_ever(g, r);
                                e.is_some_and(|x| about.contains(&x))
                            };
                            // (An ability that resolves is named by what it's of.)
                            let of = match r {
                                Ref::TriggerOf(of) | Ref::AbilityOf(of) => is(of),
                                _ => false,
                            };
                            // (Whom a creature is made to attack is said of the creature.)
                            let of = of || attacks(d, &e.what);
                            if !of && !is(r) {
                                continue;
                            }
                        }
                        None if !own => {}
                        _ => continue,
                    }
                    let (m, refuse) = match &e.what {
                        What::Check(_) => continue,
                        What::Do(m) => (m, false),
                        What::Refuse(m) => (m, true),
                    };
                    self.also.clear();
                    self.refusing = refuse;
                    let fit = match self.fit(g, &k, i, d, m) {
                        Fit::No if refuse && says_it(d, m) => Fit::Illegal(format!("{m:?}")),
                        f => f,
                    };
                    match (fit, refuse) {
                        (Fit::No, _) => {}
                        (Fit::Illegal(w), true) => {
                            self.queues.get_mut(&k)?.remove(i);
                            self.trace.push(format!("refused, as said: {w}"));
                            refused = Some(topic(m));
                            continue 'again;
                        }
                        (Fit::Illegal(w), false) if required && self.trying() => {
                            self.queues.get_mut(&k)?.remove(i);
                            self.impossible = Some(w);
                            return Some(Answer::Default);
                        }
                        (Fit::Illegal(w), false) => {
                            if matches!(m, Move::Attack(_) | Move::Block(_)) {
                                tried.push(i);
                            }
                            illegal.push(w)
                        }
                        // (What is refused is the choice that comes after this one.)
                        (Fit::Yes(_, Some(_)), true) => {}
                        (Fit::Yes(..), true) if required => {
                            self.queues.get_mut(&k)?.remove(i);
                            let m = brief(&format!("{m:?}"), 200);
                            self.fail(g, format!("isn't refused: {m}"));
                            continue 'again;
                        }
                        (Fit::Yes(..), true) => {}
                        (Fit::Yes(a, _), false) if std::mem::take(&mut self.pay) => {
                            self.pay_from(g, &k, &[]);
                            return Some(a);
                        }
                        (Fit::Yes(a, rest), false) => {
                            if refused.is_some_and(|t| t != topic(m)) {
                                let m = brief(&format!("{m:?}"), 200);
                                self.fail(g, format!("what was refused is answered by {m}"));
                            }
                            let mut gone = std::mem::take(&mut self.also);
                            if matches!(m, Move::Attack(_) | Move::Block(_)) {
                                gone.append(&mut tried);
                            }
                            let q = self.queues.get_mut(&k)?;
                            match rest {
                                Some(m) => q[i].what = What::Do(m),
                                None => gone.push(i),
                            }
                            gone.sort_unstable();
                            for j in gone.into_iter().rev() {
                                q.remove(j);
                            }
                            return Some(a);
                        }
                    }
                }
            }
            break;
        }
        if let Some(w) = illegal.first().filter(|_| required) {
            self.fail(g, w.clone());
            return Some(Answer::Default);
        }
        None
    }

    /// The objects a question is about: its source, the object an ability is of, and what
    /// these were and have become.
    fn about(&self, g: &Game, d: &Decision) -> Vec<Entity> {
        let mut of: Vec<ObjectId> = source_of(d)
            .into_iter()
            .flat_map(|s| [s, behind(g, s)])
            .collect();
        // (A spell that is countered unless its controller pays.)
        if let Decision::YesNo { prompt, .. } = d {
            if let Some((_, spell)) = prompt.split_once(" counter ") {
                let is = |id: &ObjectId| spell.starts_with(g.obj(*id).chars.name.as_str());
                of.extend(g.stack.iter().copied().filter(is));
            }
        }
        let mut out = Vec::new();
        for id in of {
            out.push(id);
            let mut x = id;
            while let Some(n) = g.obj(x).prev {
                out.push(n);
                x = n;
            }
            out.push(g.current(id));
        }
        out.into_iter().map(Entity::Object).collect()
    }

    fn picked(&self, g: &Game, v: &[Ref]) -> Result<Vec<Entity>, String> {
        v.iter()
            .map(|r| {
                let e = self.names.find(g, r);
                e.ok_or_else(|| format!("{r:?} isn't there"))
            })
            .collect()
    }

    fn fit(&mut self, g: &Game, k: &Key, i: usize, d: &Decision, m: &Move) -> Fit {
        let legal = |a: Answer, rest: Option<Move>| match unfit(g, d, &a) {
            None => Fit::Yes(a, rest),
            Some(e) => Fit::Illegal(format!("{e}: {}", brief(&format!("{m:?} for {d:?}"), 400))),
        };
        // (What to attach something to; any other choice of an object is another question.)
        let host;
        let m = match (d, m) {
            (
                Decision::ChooseEntities {
                    prompt,
                    candidates,
                    max,
                    ..
                },
                Move::Say(Topic::Attach, said),
            ) => {
                let other = ["Sacrifice", "Return", "Discard", "Search", "Copy"];
                // (An Aura's own choice as it enters has an answer of its own among those given.)
                let answers = self.queues.get(k).into_iter().flatten().map(|e| &e.what);
                let mut answers = answers.take_while(|w| matches!(w, What::Do(Move::Say(..))));
                let own = prompt.starts_with("Choose a creature on the battlefield")
                    && answers.any(|w| matches!(w, What::Do(Move::Say(Topic::Choose, _))));
                // (Players are chosen as such, here or for another Aura.)
                let players = candidates.iter().all(|c| c.object().is_none());
                if own
                    || other.iter().any(|w| prompt.starts_with(w))
                    || pays_with(prompt)
                    || players
                    || *max > 1
                {
                    return Fit::No;
                }
                host = Move::Say(Topic::Choose, said.clone());
                &host
            }
            // (What is tapped to pay isn't what is copied.)
            (Decision::ChooseEntities { prompt, .. }, Move::Say(Topic::Copy, _))
                if pays_with(prompt) =>
            {
                return Fit::No;
            }
            (_, m) => m,
        };
        match (d, m) {
            (
                Decision::ChooseTargets {
                    source,
                    text,
                    candidates,
                    ..
                },
                Move::Targets(slots),
            ) if text.starts_with(ANOTHER_TARGET) => {
                // One target after another; one that is named again stays.
                let now = current_targets(g, *source);
                let here = format!("{KEPT}{source:?} ");
                let other = |n: &String| n.starts_with(KEPT) && !n.starts_with(&here);
                if slots.iter().all(|(n, _)| other(n)) {
                    return Fit::No;
                }
                let mut rest = slots.clone();
                let mut next = None;
                for (_, v) in &mut rest {
                    let at = v.iter().position(|r| {
                        let e = self.names.find(g, r);
                        e.is_some_and(|e| candidates.contains(&e))
                    });
                    if let Some(i) = at {
                        next = self.names.find(g, &v.remove(i));
                        break;
                    }
                }
                if next.is_none() {
                    let gone = slots.iter().flat_map(|(_, v)| v);
                    let gone = gone.filter(|r| {
                        let e = self.names.find(g, r);
                        !e.is_some_and(|e| now.contains(&e))
                    });
                    if let Some(r) = gone.into_iter().next() {
                        return Fit::Illegal(format!("{r:?} can't be a new target"));
                    }
                }
                rest.retain(|(_, v)| !v.is_empty());
                for (n, v) in &mut rest {
                    let is = |r: &Ref| self.names.find(g, r).is_some_and(|e| now.contains(&e));
                    if v.iter().all(is) && !n.starts_with(KEPT) {
                        *n = format!("{here}{n}");
                    }
                }
                // (What stays may be asked about after this one.)
                let kept = rest.iter().flat_map(|(_, v)| v).count();
                let rest = (kept > 0 && now.len() > 1).then_some(Move::Targets(rest));
                legal(Answer::Entities(next.into_iter().collect()), rest)
            }
            (
                Decision::ChooseTargets {
                    candidates,
                    min,
                    max,
                    ..
                },
                Move::TargetCounts(counts),
            ) => {
                let could = |n: u32| n >= *min && n <= *max && n as usize <= candidates.len();
                let Some(j) = counts.iter().position(|(_, n)| could(*n)) else {
                    return Fit::Illegal(format!("not that many targets: {counts:?}"));
                };
                let mut rest = counts.clone();
                let (_, n) = rest.remove(j);
                let rest = (!rest.is_empty()).then_some(Move::TargetCounts(rest));
                if n as usize == candidates.len() || n == 0 {
                    let v = match n {
                        0 => vec![],
                        _ => candidates.clone(),
                    };
                    return legal(Answer::Entities(v), rest);
                }
                // The targets are the next answer.
                let q = self.queues.get(k).cloned().unwrap_or_default();
                for (j, e) in q.iter().enumerate().skip(i + 1) {
                    let What::Do(m @ Move::Targets(_)) = &e.what else {
                        continue;
                    };
                    match self.fit(g, k, j, d, m) {
                        Fit::Yes(a, None) if rest.is_none() => {
                            self.also.push(j);
                            return Fit::Yes(a, None);
                        }
                        Fit::Yes(..) => return Fit::No,
                        f => return f,
                    }
                }
                Fit::No
            }
            (Decision::ChooseTargets { .. }, Move::Targets(slots)) => {
                if slots.iter().all(|(n, _)| n.starts_with(KEPT)) {
                    return Fit::No;
                }
                let slots = self.one_by_one(g, slots, d);
                match self.slot(g, &slots, d) {
                    Err(e) => Fit::Illegal(e),
                    Ok(n) => {
                        let mut rest = slots.clone();
                        let mut r = Vec::new();
                        for j in n.into_iter().rev() {
                            r.splice(0..0, rest.remove(j).1);
                        }
                        match self.picked(g, &r) {
                            Err(e) => Fit::Illegal(e),
                            Ok(v) => legal(
                                Answer::Entities(v),
                                (!rest.is_empty()).then_some(Move::Targets(rest)),
                            ),
                        }
                    }
                }
            }
            (
                Decision::ChooseEntities {
                    candidates,
                    min,
                    max,
                    ..
                }
                | Decision::ChooseTargets {
                    candidates,
                    min,
                    max,
                    ..
                },
                Move::Say(t, said),
            ) => {
                let targets = matches!(d, Decision::ChooseTargets { .. });
                let pays = match d {
                    Decision::ChooseEntities { prompt, .. } => {
                        pays_with(prompt) || prompt.contains("(cost)")
                    }
                    _ => false,
                };
                let taps = match d {
                    Decision::ChooseEntities { prompt, .. } => prompt.starts_with(LAND_TO_TAP),
                    _ => false,
                };
                // (What is returned isn't what is sacrificed.)
                let returns = matches!(d, Decision::ChooseEntities { prompt, .. }
                    if prompt.starts_with("Return "));
                match said {
                    _ if returns && *t == Topic::Sacrifice => Fit::No,
                    Said::Nothing if taps && *t == Topic::ManaSource => {
                        legal(Answer::Entities(vec![]), None)
                    }
                    Said::Pick(v) if taps && *t == Topic::ManaSource => match self.picked(g, v) {
                        Err(e) => Fit::Illegal(e),
                        Ok(v) => legal(Answer::Entities(v), None),
                    },
                    Said::Split(..) | Said::Amounts(_) if pays => Fit::No,
                    _ if matches!(
                        t,
                        Topic::Shuffle
                            | Topic::Random
                            | Topic::Other
                            | Topic::ReverseMana
                            | Topic::ManaSource
                    ) =>
                    {
                        Fit::No
                    }
                    _ if targets && *t != Topic::Choose => Fit::No,
                    Said::Nothing if *min == 0 => legal(Answer::Entities(vec![]), None),
                    Said::No if *t == Topic::May && *min == 0 && !targets => {
                        legal(Answer::Entities(vec![]), None)
                    }
                    // "You may ... one of them": which, if there is a choice, is the next answer.
                    Said::Yes
                        if matches!(t, Topic::May | Topic::OptionalCost)
                            && *min == 0
                            && !targets =>
                    {
                        let q = self.queues.get(k).cloned().unwrap_or_default();
                        for (j, e) in q.iter().enumerate().skip(i + 1) {
                            if takes_priority(&e.what) {
                                break;
                            }
                            if let What::Refuse(Move::Say(_, Said::Pick(v))) = &e.what {
                                let v = self.picked(g, v).unwrap_or_default();
                                if v.iter().any(|e| !candidates.contains(e))
                                    || v.len() > *max as usize
                                {
                                    self.also.push(j);
                                }
                                continue;
                            }
                            let What::Do(m @ Move::Say(_, Said::Pick(_))) = &e.what else {
                                continue;
                            };
                            if let Fit::Yes(a, rest) = self.fit(g, k, j, d, m) {
                                if rest.is_none() {
                                    self.also.push(j);
                                    return Fit::Yes(a, None);
                                }
                            }
                        }
                        match candidates.as_slice() {
                            [one] => legal(Answer::Entities(vec![*one]), None),
                            _ => Fit::No,
                        }
                    }
                    Said::Pick(v) => {
                        let v = match self.picked(g, v) {
                            Ok(v) => v,
                            Err(e) => return Fit::Illegal(e),
                        };
                        // (What helps to pay for a spell is said with its mana.)
                        let helps = matches!(d, Decision::ChooseEntities { prompt, .. }
                            if pays_with(prompt));
                        if helps && !v.iter().all(|e| candidates.contains(e)) {
                            return Fit::No;
                        }
                        self.pick(g, k, i, d, *t, v, candidates, *min, *max)
                    }
                    Said::Split(away, top) => match self.picked(g, away) {
                        Err(e) => Fit::Illegal(e),
                        Ok(v) => legal(
                            Answer::Entities(v),
                            (top.len() > 1)
                                .then(|| Move::Say(*t, Said::Split(vec![], top.clone()))),
                        ),
                    },
                    Said::Amounts(v) => {
                        let who: Vec<Ref> = v.iter().map(|(r, _)| r.clone()).collect();
                        match self.picked(g, &who) {
                            Err(e) => Fit::Illegal(e),
                            Ok(w) => legal(Answer::Entities(w), Some(m.clone())),
                        }
                    }
                    _ => Fit::No,
                }
            }
            (Decision::ChooseEntities { min: 0, .. }, Move::Pay(false, _)) => {
                legal(Answer::Entities(vec![]), None)
            }
            (Decision::ChooseEntities { min: 0, .. }, Move::Pay(true, c)) if c.mana.is_none() => {
                self.fit(g, k, i, d, &Move::Say(Topic::May, Said::Yes))
            }
            (Decision::ChooseEntities { .. }, Move::AttackTarget(r)) => {
                match self.picked(g, std::slice::from_ref(r)) {
                    Err(e) => Fit::Illegal(e),
                    Ok(v) => legal(Answer::Entities(v), None),
                }
            }
            (Decision::YesNo { prompt, .. }, m) => self.yes_no(g, k, prompt, m),
            (
                Decision::OptionalCost {
                    repeatable, name, ..
                },
                Move::Say(t, said),
            ) => {
                let any = name.contains("any number of");
                let n = match (t, said) {
                    // (How many it will be is said for each of them again.)
                    (Topic::X, Said::Number(n)) if any => *n,
                    (Topic::Choose | Topic::Sacrifice, Said::Pick(v)) if any => {
                        let rest = (!v.is_empty()).then(|| m.clone());
                        return legal(Answer::Number(v.len() as i64), rest);
                    }
                    (Topic::OptionalCost, Said::Number(n)) if !*repeatable && *n > 1 => {
                        let rest = Move::Say(*t, Said::Number(n - 1));
                        return legal(Answer::Bool(true), Some(rest));
                    }
                    // ("conspire#2": of several alike.)
                    (Topic::Choose | Topic::Sacrifice, _) if name.contains('#') => return Fit::No,
                    (Topic::OptionalCost, Said::Number(n)) => *n,
                    (Topic::OptionalCost | Topic::May, Said::Yes) => 1,
                    (Topic::OptionalCost | Topic::May, Said::No) => 0,
                    (Topic::OptionalCost | Topic::Choose | Topic::Sacrifice, Said::Nothing) => 0,
                    (Topic::Choose | Topic::Sacrifice, Said::Pick(v)) => {
                        // (What it's paid with is the answer to the next question.)
                        let rest = (!v.is_empty()).then(|| m.clone());
                        return legal(Answer::Bool(!v.is_empty()), rest);
                    }
                    _ => return Fit::No,
                };
                match repeatable {
                    true => legal(Answer::Number(n), None),
                    false => legal(Answer::Bool(n > 0), None),
                }
            }
            (Decision::OptionalCost { .. }, Move::Pay(b, _)) => legal(Answer::Bool(*b), None),
            (Decision::ChooseModes { .. }, Move::Say(Topic::Modes, Said::Indices(v))) => {
                legal(Answer::Indices(v.clone()), None)
            }
            (Decision::ChooseX { .. }, Move::Say(Topic::X | Topic::Number, Said::Number(n)))
            | (
                Decision::ChooseNumber { .. },
                Move::Say(Topic::Number | Topic::X | Topic::OptionalCost, Said::Number(n)),
            ) => legal(Answer::Number(*n), None),
            // (How many, then how they're divided.)
            (Decision::ChooseNumber { prompt, .. }, Move::Say(Topic::Divide, Said::Amounts(v)))
                if prompt.contains("distribute") =>
            {
                let n = v.iter().map(|(_, n)| *n as i64).sum();
                legal(Answer::Number(n), Some(m.clone()))
            }
            (Decision::NameCard { prompt, .. }, Move::Say(Topic::Word, Said::Word(w))) => {
                let of = mtg_engine::choices::naming_filter(prompt);
                match mtg_engine::choices::valid_card_name(w, of) {
                    true => legal(Answer::Text(w.clone()), None),
                    false => Fit::Illegal(format!("{w:?} can't be named ({prompt})")),
                }
            }
            // (How a hybrid symbol is paid is no mode.)
            (Decision::ChooseOption { prompt, .. }, Move::Say(Topic::Modes, _))
                if prompt.starts_with("How will you pay") =>
            {
                Fit::No
            }
            (Decision::ChooseOption { options, .. }, m) => self.option(g, d, options, m),
            (Decision::Divide { recipients, .. }, Move::Say(Topic::Divide, Said::Amounts(v))) => {
                match self.amounts(g, v, recipients) {
                    Ok(v) => legal(Answer::Numbers(v), None),
                    Err(e) => Fit::Illegal(e),
                }
            }
            (Decision::AssignCombatDamage { recipients, .. }, Move::AssignDamage(v)) => {
                match self.amounts(g, v, recipients) {
                    Ok(v) => legal(Answer::Numbers(v), None),
                    Err(e) => Fit::Illegal(e),
                }
            }
            (
                Decision::Scry { cards } | Decision::Surveil { cards },
                Move::Say(Topic::Look, Said::Split(away, top)),
            ) => {
                // (Said from the top down; ours go to the bottom one by one.)
                let mut away: Vec<ObjectId> = match self.picked(g, away) {
                    Ok(v) => v.iter().filter_map(|e| e.object()).collect(),
                    Err(e) => return Fit::Illegal(e),
                };
                if matches!(d, Decision::Scry { .. }) {
                    away.reverse();
                }
                let mut on_top: Vec<ObjectId> = match self.picked(g, top) {
                    Ok(v) => v.iter().filter_map(|e| e.object()).collect(),
                    Err(e) => return Fit::Illegal(e),
                };
                if on_top.is_empty() {
                    on_top = cards
                        .iter()
                        .filter(|c| !away.contains(c))
                        .copied()
                        .collect();
                }
                let mut all: Vec<ObjectId> = away.iter().chain(&on_top).copied().collect();
                let mut want = cards.clone();
                all.sort_unstable();
                want.sort_unstable();
                match all == want {
                    true => Fit::Yes(Answer::Split(on_top, away), None),
                    false => Fit::Illegal(format!("{m:?} isn't of the cards looked at")),
                }
            }
            (Decision::Order { prompt, items }, Move::Say(t, Said::Ordered(v))) => {
                let triggers = prompt.contains("triggered abilities");
                if triggers != (*t == Topic::OrderTriggers) {
                    return Fit::No;
                }
                match self.order(g, items, v) {
                    // (It may be the order of other things.)
                    Fit::Illegal(_) if !triggers && !self.refusing => Fit::No,
                    f => f,
                }
            }
            (Decision::Order { items, .. }, Move::Say(Topic::Look, Said::Split(away, top)))
                if away.is_empty() || top.is_empty() =>
            {
                let v = if away.is_empty() { top } else { away };
                match self.order(g, items, v) {
                    // (It's of cards that are looked at later.)
                    Fit::Illegal(_) if !self.refusing => Fit::No,
                    f => f,
                }
            }
            (Decision::DeclareAttackers { options }, Move::Attack(v)) => {
                self.attack(g, k, options, v)
            }
            // (Which creatures attack is chosen by someone else.)
            (Decision::DeclareAttackers { options }, Move::AttackTarget(_)) => {
                let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
                if q.iter()
                    .any(|e| matches!(e.what, What::Do(Move::Attack(_))))
                {
                    return Fit::No;
                }
                let whose = |e: &Entry| match &e.what {
                    What::Do(Move::AttackTarget(_)) => e.source.clone(),
                    _ => None,
                };
                let who: Vec<Ref> = q.iter().filter_map(whose).collect();
                if who.is_empty() {
                    return Fit::No;
                }
                let f = self.attack(g, k, options, &who);
                self.also.retain(|j| *j != i);
                f
            }
            (Decision::DeclareBlockers { options }, Move::Block(v)) => {
                let mut pairs = Vec::new();
                for (b, a) in v {
                    let ids = self.picked(g, a).map(|v| (self.names.find(g, b), v));
                    match ids {
                        Ok((Some(Entity::Object(b)), a)) => {
                            pairs.extend(a.iter().filter_map(|e| e.object()).map(|a| (b, a)))
                        }
                        Ok(_) => return Fit::Illegal(format!("{b:?} isn't there")),
                        Err(e) => return Fit::Illegal(e),
                    }
                }
                match combat::block_declaration_legal(g, options, &pairs) {
                    true => Fit::Yes(Answer::Blockers(pairs), None),
                    false => Fit::Illegal(format!("the block isn't legal: {v:?}")),
                }
            }
            _ => Fit::No,
        }
    }

    /// An answer naming objects: as many as the question takes, or with the next answers about
    /// the same thing as many as it needs.
    #[allow(clippy::too_many_arguments)]
    fn pick(
        &mut self,
        g: &Game,
        k: &Key,
        i: usize,
        d: &Decision,
        t: Topic,
        mut v: Vec<Entity>,
        candidates: &[Entity],
        min: u32,
        max: u32,
    ) -> Fit {
        let within = v.iter().filter(|e| candidates.contains(e)).count();
        if within < v.len()
            && within >= (min as usize).max(1)
            && v.len() > max as usize
            && !self.refusing
            && matches!(d, Decision::ChooseEntities { .. })
        {
            // (One question for each kind of thing.)
            let (mut now, mut later): (Vec<Entity>, Vec<Entity>) =
                v.into_iter().partition(|e| candidates.contains(e));
            later.splice(0..0, now.split_off(now.len().min(max as usize)));
            let after = later.iter().map(Names::id).collect();
            let rest = Some(Move::Say(t, Said::Pick(after)));
            return match unfit(g, d, &Answer::Entities(now.clone())) {
                None => Fit::Yes(Answer::Entities(now), rest),
                Some(e) => Fit::Illegal(e.to_string()),
            };
        }
        // (Of several with one name, the number says which: another number than here when the
        // cards were exiled before the choice there and are still to be here.)
        let labels = &self.names.labels;
        let labelled = |e: &Entity| labels.values().any(|o| Entity::Object(*o) == *e);
        let asked = matches!(d, Decision::ChooseEntities { .. }) && !self.refusing;
        for e in (v.iter_mut()).filter(|e| asked && !candidates.contains(e) && !labelled(e)) {
            let name = |e: &Entity| Some(super::exact::printed_name(g, e.object()?));
            let mut same = candidates.iter().filter(|c| name(c) == name(e));
            if let (Some(c), None) = (same.next(), same.next()) {
                *e = *c;
            }
        }
        if let Some(e) = v.iter().find(|e| !candidates.contains(e)) {
            return Fit::Illegal(format!(
                "{} isn't among {}",
                self.names.show(g, *e),
                brief(&format!("{d:?}"), 300)
            ));
        }
        let mut rest = None;
        if v.len() > max as usize && max > 0 && !self.refusing {
            // (One question for each.)
            let after: Vec<Ref> = v.split_off(max as usize).iter().map(Names::id).collect();
            rest = Some(Move::Say(t, Said::Pick(after)));
        }
        let mut later = i + 1;
        let mut used = Vec::new();
        while v.len() < min as usize {
            let next = self.queues.get(k).and_then(|q| q.get(later));
            let Some(e) = next else { break };
            if let What::Do(Move::Say(u, Said::Pick(w))) = &e.what {
                match self.picked(g, w) {
                    Ok(w) if *u == t && v.len() + w.len() <= max as usize => {
                        if w.iter().all(|e| candidates.contains(e) && !v.contains(e)) {
                            v.extend(w);
                            used.push(later);
                        }
                    }
                    _ => break,
                }
            }
            later += 1;
        }
        // (Chosen one after the other there, until one of the answers is for none, or all at
        // once here: or the answers after this one are to other questions.)
        let mut more = (Vec::new(), Vec::new());
        while !self.refusing && rest.is_none() && v.len() + more.0.len() < max as usize {
            let next = self.queues.get(k).and_then(|q| q.get(later));
            match next.map(|e| &e.what) {
                Some(What::Do(Move::Say(u, Said::Pick(w)))) if *u == t => {
                    let w = self.picked(g, w).unwrap_or_default();
                    let new = |e: &Entity| {
                        candidates.contains(e) && !v.contains(e) && !more.0.contains(e)
                    };
                    if !w.iter().all(new) {
                        break;
                    }
                    more.1.push(later);
                    if w.is_empty() {
                        break;
                    }
                    more.0.extend(w);
                }
                Some(What::Refuse(Move::Say(u, Said::Pick(w)))) if *u == t => {
                    let w = self.picked(g, w).unwrap_or_default();
                    if w.iter().all(|e| candidates.contains(e)) {
                        // (Only our question knows whether these go together.)
                        self.unread_left = Some("a refusal within a choice of several".into());
                        break;
                    }
                    more.1.push(later);
                }
                _ => break,
            }
            later += 1;
        }
        if !more.0.is_empty() && self.another_way(2) == 1 {
            v.extend(more.0);
            used.extend(more.1);
        }
        let a = Answer::Entities(v);
        if let Some(e) = unfit(g, d, &a) {
            return Fit::Illegal(format!("{e}: {}", brief(&format!("{a:?} for {d:?}"), 400)));
        }
        self.also.extend(used);
        Fit::Yes(a, rest)
    }

    fn yes_no(&mut self, g: &Game, k: &Key, prompt: &str, m: &Move) -> Fit {
        let yes = |b: bool| Fit::Yes(Answer::Bool(b), None);
        match m {
            Move::Targets(_) if retargets(prompt) => Fit::Yes(Answer::Bool(true), Some(m.clone())),
            Move::Say(Topic::May, Said::Yes) if retargets(prompt) => {
                Fit::Yes(Answer::Bool(true), None)
            }
            Move::Pay(b, c) => {
                if *b {
                    self.pay_from(g, k, c.mana.as_deref().unwrap_or(&[]));
                }
                yes(*b)
            }
            // (What they do is the answer.)
            Move::AttackTarget(_) | Move::Targets(_)
                if prompt.starts_with("Do what you may do?") =>
            {
                Fit::Yes(Answer::Bool(true), Some(m.clone()))
            }
            // (Paid from the sources said after it.)
            Move::Say(Topic::ManaSource, _)
                if prompt.starts_with("Activate mana abilities") || prompt.starts_with("Pay {") =>
            {
                self.pay = true;
                yes(true)
            }
            // (A bid, or a number of cards that may be none: which is the next answer.)
            Move::Say(Topic::Number, Said::Number(n))
                if prompt.starts_with("Top the high bid")
                    || prompt.contains("choose a number")
                    || prompt.contains("draw up to ") =>
            {
                // (One that doesn't top the bid passes.)
                let bid = prompt
                    .split_once("high bid of ")
                    .and_then(|(_, b)| b.split(' ').next().and_then(|b| b.parse::<i64>().ok()));
                match *n > bid.unwrap_or(0) {
                    true => Fit::Yes(Answer::Bool(true), Some(m.clone())),
                    false => yes(false),
                }
            }
            // (Abundance: a kind instead of the draw, or none.)
            Move::Say(Topic::Word, Said::Nothing) => yes(false),
            Move::Say(Topic::Word, Said::Word(w))
                if prompt.starts_with("Apply: ")
                    && prompt.to_lowercase().contains(&w.to_lowercase()) =>
            {
                Fit::Yes(Answer::Bool(true), Some(m.clone()))
            }
            // (A cost paid any number of times, asked for one by one: how often.)
            Move::Say(Topic::Number, Said::Number(n)) if prompt.starts_with("Pay {") => {
                if *n <= 0 {
                    return yes(false);
                }
                self.pay_from(g, k, &[]);
                let left = Move::Say(Topic::Number, Said::Number(n - 1));
                Fit::Yes(Answer::Bool(true), Some(left))
            }
            Move::Say(t, said) => match (t, said) {
                (
                    Topic::May | Topic::OptionalCost | Topic::Commander | Topic::CallCoin,
                    Said::Yes,
                ) => yes(true),
                (
                    Topic::May | Topic::OptionalCost | Topic::Commander | Topic::CallCoin,
                    Said::No,
                ) => yes(false),
                (Topic::OptionalCost, Said::Number(n)) => match n {
                    0 | 1 => yes(*n > 0),
                    n => Fit::Yes(Answer::Bool(true), Some(Move::Say(*t, Said::Number(n - 1)))),
                },
                (
                    Topic::Choose
                    | Topic::Copy
                    | Topic::Search
                    | Topic::Sacrifice
                    | Topic::Discard
                    | Topic::Vote,
                    Said::Nothing,
                ) => yes(false),
                (
                    Topic::Choose | Topic::Copy | Topic::Search | Topic::Sacrifice | Topic::Discard,
                    Said::Pick(v),
                ) => match v.is_empty() {
                    true => yes(false),
                    // (What is chosen is the next answer.)
                    false => Fit::Yes(Answer::Bool(true), Some(m.clone())),
                },
                (Topic::Copy, Said::Word(_)) => Fit::No,
                (Topic::Word, Said::Word(w)) => {
                    let p = prompt.to_lowercase();
                    let w = w.to_lowercase();
                    let other = match w.as_str() {
                        "top" => "bottom",
                        "bottom" => "top",
                        "over" => "under",
                        "under" => "on top",
                        "holds" => return yes(true),
                        "doesnothold" => return yes(false),
                        "payslife" if p.contains("life") => return yes(true),
                        "paysmana" if p.contains("life") => return yes(false),
                        _ => return Fit::No,
                    };
                    match (p.contains(&w), p.contains(other)) {
                        (true, false) => yes(true),
                        (false, true) => yes(false),
                        _ => Fit::No,
                    }
                }
                _ => Fit::No,
            },
            _ => Fit::No,
        }
    }

    /// The player pays from these sources and those their next answers say, and no others.
    pub fn pay_from(&mut self, g: &Game, k: &Key, said: &[Ref]) {
        let mut refs = said.to_vec();
        if let Some(q) = self.queues.get_mut(k) {
            let next = q.iter().position(|e| takes_priority(&e.what));
            let rest = q.split_off(next.unwrap_or(q.len()));
            q.retain(|e| match &e.what {
                What::Do(Move::Say(Topic::ManaSource, s)) => {
                    if let Said::Pick(v) = s {
                        refs.extend(v.iter().cloned());
                    }
                    false
                }
                _ => true,
            });
            q.extend(rest);
        }
        let mut ids = Vec::new();
        for r in refs {
            match self.names.find(g, &r) {
                Some(Entity::Object(o)) => ids.push(o),
                _ => self.fail(g, format!("no source of mana {r:?}")),
            }
        }
        let p = PlayerId(k.2 as u8);
        self.sources.extend(ids.iter().map(|id| (p, *id)));
        let mut m = lock(&self.mana);
        m.entry(p).or_default().extend(ids);
    }

    fn option(&mut self, g: &Game, d: &Decision, options: &[String], m: &Move) -> Fit {
        let at = |i: Option<usize>, what: &str| match i {
            Some(i) => Fit::Yes(Answer::Index(i), None),
            None => Fit::Illegal(format!(
                "{what:?} isn't among {}",
                brief(&format!("{d:?}"), 400)
            )),
        };
        let word = |w: &str| {
            let w = match w.to_lowercase().as_str() {
                "over" => "on top",
                "payslife" => "life",
                "holds" => "yes",
                "doesnothold" => "no",
                _ => w,
            };
            let exact = options.iter().position(|o| same_word(o, w));
            exact.or_else(|| {
                // ("SacrificeFood"; "artifacts" where the option is "artifact".)
                let want = words_of(w);
                let same = |a: &String, b: &String| {
                    a == b || a.strip_suffix('s') == Some(b) || b.strip_suffix('s') == Some(a)
                };
                let has = |o: &String| {
                    let own = words_of(o);
                    want.iter().all(|w| own.iter().any(|x| same(x, w)))
                };
                let mut v = (0..options.len()).filter(|i| has(&options[*i]));
                let first = v.next()?;
                (v.next().is_none() && !want.is_empty()).then_some(first)
            })
        };
        let yes = |b: bool| {
            let (y, n) = (word("yes"), word("no"));
            match (y, n) {
                (Some(y), Some(n)) => Fit::Yes(Answer::Index(if b { y } else { n }), None),
                _ => Fit::No,
            }
        };
        let prompt = match d {
            Decision::ChooseOption { prompt, .. } => prompt.as_str(),
            _ => "",
        };
        match m {
            // ("You may put it onto the battlefield instead.")
            Move::Say(Topic::May, said @ (Said::Yes | Said::No))
                if prompt.starts_with("Choose where to put the found card")
                    && options.len() == 2 =>
            {
                let hand = options.iter().position(|o| o.contains("hand"));
                at(hand.map(|h| if *said == Said::No { h } else { 1 - h }), "")
            }
            // (Two at once, said one after the other.)
            Move::Say(Topic::Word, Said::Word(w)) if prompt == "Choose colors" => {
                let k = key(g, self.asked);
                let q = self.queues.get(&k).map(Vec::as_slice).unwrap_or(&[]);
                let two = |e: &Entry| match &e.what {
                    What::Do(Move::Say(Topic::Word, Said::Word(x))) if x != w => Some(x.clone()),
                    _ => None,
                };
                let next = q.iter().enumerate().find_map(|(j, e)| Some((j, two(e)?)));
                let Some((j, x)) = next else {
                    return Fit::No;
                };
                let both = word(&format!("{w} {x}"));
                if both.is_some() {
                    self.also.push(j);
                }
                at(both, "two colors")
            }
            // ("first strike and lifelink", asked for one by one.)
            Move::Say(Topic::Word, Said::Word(w))
                if prompt.contains(" of ") && w.contains(" and ") =>
            {
                let (a, rest) = w.split_once(" and ").unwrap_or((w, ""));
                match word(a) {
                    None => Fit::No,
                    Some(i) => {
                        let rest = Move::Say(Topic::Word, Said::Word(rest.to_string()));
                        Fit::Yes(Answer::Index(i), Some(rest))
                    }
                }
            }
            // (Endure: whether it's paid for in counters.)
            Move::Pay(b, _) if matches!(options, [a, _] if a.starts_with("Put ") && a.ends_with(" counters on it")) => {
                Fit::Yes(Answer::Index(usize::from(!*b)), None)
            }
            Move::Pay(b, _) => yes(*b),
            Move::Say(t, said) => match said {
                Said::Unread(_) => Fit::No,
                Said::Yes if *t == Topic::CallCoin => at(word("heads"), "heads"),
                Said::No if *t == Topic::CallCoin => at(word("tails"), "tails"),
                Said::Yes => yes(true),
                Said::No => yes(false),
                // (The word replaced, then the word that replaces it.)
                Said::Words(v) if *t == Topic::WordSwap => match v.split_first() {
                    None => Fit::No,
                    Some((w, rest)) => match word(w) {
                        None => Fit::Illegal(format!("{w:?} isn't among the words")),
                        Some(i) => Fit::Yes(
                            Answer::Index(i),
                            (!rest.is_empty()).then(|| Move::Say(*t, Said::Words(rest.to_vec()))),
                        ),
                    },
                },
                Said::Word(w) if same_word(w, "PaysMana") => {
                    let by_mana = |o: &String| o.starts_with('{') && !o.contains(':');
                    let mut v = (0..options.len()).filter(|i| by_mana(&options[*i]));
                    match (v.next(), v.next()) {
                        (Some(i), None) => at(Some(i), w),
                        _ => Fit::No,
                    }
                }
                Said::Pick(v) if options.iter().all(|o| o.starts_with("Pile ")) => {
                    self.pile(g, options, v)
                }
                Said::Word(w) if *t == Topic::ManaType => at(mana_option(options, w), w),
                Said::Word(w)
                    if options
                        .iter()
                        .all(|o| matches!(o.as_str(), "W" | "U" | "B" | "R" | "G" | "C")) =>
                {
                    match same_letter(options, w) {
                        None => Fit::No,
                        i => at(i, w),
                    }
                }
                Said::Word(w) => match (word(w), options.len()) {
                    (None, _) => Fit::No,
                    (i, _) => at(i, w),
                },
                Said::Number(n) if matches!(t, Topic::Number | Topic::OptionalCost) => {
                    match word(&n.to_string()) {
                        None => Fit::No,
                        i => at(i, ""),
                    }
                }
                Said::Indices(v) if *t == Topic::Modes => match v.as_slice() {
                    [i] => at((*i < options.len()).then_some(*i), "a mode"),
                    _ => Fit::No,
                },
                Said::Pick(v) if matches!(t, Topic::Choose | Topic::Vote | Topic::Copy) => {
                    // (A half that is named, not the card.)
                    if let [Ref::Named(n, 1)] = v.as_slice() {
                        if let Some(i) = word(n) {
                            return at(Some(i), n);
                        }
                    }
                    let Ok(e) = self.picked(g, v) else {
                        return Fit::No;
                    };
                    if let [Entity::Object(o)] = e.as_slice() {
                        let o = g.obj(*o);
                        let name = &o.chars.name;
                        let whose = format!("{:?}'s {name}", o.controller);
                        let of = format!("P{}'s {name}", o.controller.idx());
                        if let Some(i) = options.iter().position(|x| *x == whose || *x == of) {
                            return at(Some(i), "");
                        }
                    }
                    match e.as_slice() {
                        [e] => {
                            let name = match e {
                                Entity::Object(o) => g.obj(*o).chars.name.to_string(),
                                Entity::Player(p) => g.player(*p).name.clone(),
                            };
                            match word(&name) {
                                None => Fit::No,
                                i => at(i, &name),
                            }
                        }
                        _ => Fit::No,
                    }
                }
                _ => Fit::No,
            },
            _ => Fit::No,
        }
    }

    /// The pile of those cards ("Pile 1: Shock, Island", "Pile 2: face-down pile of 3 card(s)").
    fn pile(&self, g: &Game, options: &[String], v: &[Ref]) -> Fit {
        let Ok(cards) = self.picked(g, v) else {
            return Fit::Illegal("the pile's cards aren't there".into());
        };
        let mut names: Vec<String> = cards
            .iter()
            .filter_map(|e| e.object())
            .map(|o| g.obj(o).base.name.to_string())
            .collect();
        names.sort();
        let is = |o: &String| {
            let of = o.split_once(": ").map_or("", |x| x.1);
            if let Some(n) = of.strip_prefix("face-down pile of ") {
                return n.split(' ').next() == Some(cards.len().to_string().as_str());
            }
            // (A name may have a comma in it.)
            let mut want = names.join(", ");
            let mut have: Vec<char> = of.chars().collect();
            let mut need: Vec<char> = want.drain(..).collect();
            have.sort_unstable();
            need.sort_unstable();
            have == need
        };
        let mut fit = (0..options.len()).filter(|i| is(&options[*i]));
        match (fit.next(), fit.next()) {
            (Some(i), None) => Fit::Yes(Answer::Index(i), None),
            _ => Fit::Illegal(format!("which of {options:?} is {v:?}")),
        }
    }

    fn amounts(
        &self,
        g: &Game,
        v: &[(Ref, u32)],
        recipients: &[Entity],
    ) -> Result<Vec<i64>, String> {
        let mut out = vec![0i64; recipients.len()];
        for (r, n) in v {
            let e = self.names.find(g, r);
            let i = e.and_then(|e| recipients.iter().position(|x| *x == e));
            let i = i.ok_or_else(|| format!("{r:?} isn't among the recipients"))?;
            out[i] += *n as i64;
        }
        Ok(out)
    }

    /// The order of the items of a question: by the objects they are of, or by name.
    fn order(&mut self, g: &Game, items: &[String], v: &[Ref]) -> Fit {
        if v.len() != items.len() {
            return Fit::No;
        }
        let of = &g.special.ordering;
        // (What has no source is what the others leave.)
        let mut found: Vec<Option<usize>> = Vec::new();
        for r in v {
            if matches!(r, Ref::NoSource) {
                found.push(None);
                continue;
            }
            let e = self.names.find_ever(g, r).and_then(|e| e.object());
            let free = |i: &usize| !found.contains(&Some(*i));
            let i = if of.len() == items.len() {
                // (What has left is known by what it was or by what it became.)
                let is = |a: ObjectId, b: ObjectId| a == b || g.current(a) == g.current(b);
                (0..items.len())
                    .filter(free)
                    .find(|i| e.is_some_and(|e| is(of[*i], e)))
                    .or_else(|| self.names.entering(g, of, r).filter(free))
            } else {
                let name = e.map(|e| g.obj(e).chars.name.to_string());
                (0..items.len())
                    .filter(free)
                    .find(|i| name.as_ref().is_some_and(|n| same_word(&items[*i], n)))
            };
            match i {
                Some(i) => found.push(Some(i)),
                None => return Fit::Illegal(format!("{r:?} isn't among {items:?}")),
            }
        }
        let mut rest = (0..items.len()).filter(|i| !found.contains(&Some(*i)));
        let out = found.iter().filter_map(|i| i.or_else(|| rest.next()));
        let out: Vec<usize> = out.collect();
        Fit::Yes(Answer::Indices(out), None)
    }

    fn attack(&mut self, g: &Game, k: &Key, options: &[(ObjectId, Vec<Entity>)], v: &[Ref]) -> Fit {
        let ids = match self.picked(g, v) {
            Ok(v) => v,
            Err(e) => return Fit::Illegal(e),
        };
        // (What is attacked, where the scenario doesn't say it: the ways that are legal.)
        let mut ways: Vec<Vec<(ObjectId, Entity)>> = vec![vec![]];
        let mut used: Vec<usize> = Vec::new();
        for id in ids.iter().filter_map(|e| e.object()) {
            let Some((_, to)) = options.iter().find(|(a, _)| *a == id) else {
                let who = self.names.show(g, Entity::Object(id));
                return Fit::Illegal(format!("{who} can't attack"));
            };
            let queue = self.queues.get(k).cloned().unwrap_or_default();
            let said = |own: bool| {
                queue.iter().enumerate().find_map(|(i, e)| match &e.what {
                    What::Do(Move::AttackTarget(r)) if !used.contains(&i) => {
                        let mine = e
                            .source
                            .as_ref()
                            .map(|s| self.names.find(g, s) == Some(Entity::Object(id)));
                        (mine == own.then_some(true)).then_some((i, r))
                    }
                    _ => None,
                })
            };
            let targets: Vec<Entity> = match said(true).or_else(|| said(false)) {
                Some((i, r)) => {
                    used.push(i);
                    match self.names.find(g, r) {
                        Some(e) => vec![e],
                        None => return Fit::Illegal("what is attacked isn't there".into()),
                    }
                }
                None => to.clone(),
            };
            ways = ways
                .iter()
                .flat_map(|w| {
                    targets.iter().map(move |t| {
                        let mut w = w.clone();
                        w.push((id, *t));
                        w
                    })
                })
                .take(4096)
                .collect();
        }
        ways.retain(|w| combat::attack_declaration_legal(g, options, w));
        let decl = match ways.as_slice() {
            [] => return Fit::Illegal(format!("the attack isn't legal: {v:?}")),
            [one] => one.clone(),
            // (Which costs what to attack is all that may set them apart.)
            more => {
                let i = self.way(more.len(), format!("whom {v:?} attack"));
                more[i].clone()
            }
        };
        self.also.extend(used);
        Fit::Yes(Answer::Attackers(decl), None)
    }

    /// The cards of a new order, one of several alike being as good as another: a number that
    /// is of a card elsewhere means one of that name that is there.
    fn of_library(&mut self, g: &Game, library: &[ObjectId], v: &[Ref]) -> Vec<Ref> {
        let there = |s: &Self, r: &Ref| {
            let o = s.names.find(g, r).and_then(|e| e.object());
            o.filter(|o| library.contains(o))
        };
        let mut used: Vec<ObjectId> = v.iter().filter_map(|r| there(self, r)).collect();
        let mut out = Vec::new();
        for r in v {
            let (Ref::Named(n, _), None) = (r, there(self, r)) else {
                out.push(r.clone());
                continue;
            };
            let alike = |o: &&ObjectId| {
                let x = g.obj(**o);
                x.chars.name.as_str() == n.as_str() && !used.contains(o)
            };
            match library.iter().find(alike) {
                None => out.push(r.clone()),
                Some(o) => {
                    let what = format!("which {n} of the library is {r:?}?");
                    self.loose.push((Loose::Chance, what));
                    used.push(*o);
                    out.push(Names::id(&Entity::Object(*o)));
                }
            }
        }
        out
    }

    /// How something left to chance turns out: the active player's next entry for it.
    fn chance(&mut self, g: &Game, c: &Chance) -> Option<Answer> {
        let k = key(g, g.turn.active.idx());
        let q = self.queues.get(&k)?.clone();
        let mut gone = 0;
        for (i, e) in q.iter().enumerate() {
            let i = i - gone;
            if let (
                Chance::Pick { from, .. },
                What::Refuse(Move::Say(Topic::Random, Said::Pick(v))),
            ) = (c, &e.what)
            {
                let v = self.picked(g, v).unwrap_or_default();
                if v.iter().any(|e| from.contains(e)) && !v.is_empty() {
                    self.fail(g, format!("isn't refused: {:?}", e.what));
                }
                self.queues.get_mut(&k)?.remove(i);
                gone += 1;
                continue;
            }
            let What::Do(Move::Say(t, said)) = &e.what else {
                continue;
            };
            let a = match (c, t, said) {
                (
                    Chance::Shuffle { library } | Chance::Bottom { cards: library },
                    Topic::Shuffle,
                    Said::Pick(v),
                ) => {
                    let v = match {
                        let v = self.of_library(g, library, v);
                        self.picked(g, &v)
                    } {
                        Ok(v) => v,
                        Err(e) => {
                            self.fail(g, format!("shuffle: {e}"));
                            return None;
                        }
                    };
                    // (A token put there is gone by now for one side or the other; a card found is
                    // set aside for the scenario.)
                    let token = |o: ObjectId| g.obj(o).kind == ObjKind::Token;
                    let mut order: Vec<ObjectId> = v.iter().filter_map(|e| e.object()).collect();
                    order.retain(|o| library.contains(o) || !token(*o));
                    if let Some(o) = order.iter().find(|o| !library.contains(o)) {
                        let who = self.names.show(g, Entity::Object(*o));
                        self.fail(g, format!("shuffle: {who} isn't among the cards"));
                        return None;
                    }
                    for o in library {
                        if !order.contains(o) {
                            let who = self.names.show(g, Entity::Object(*o));
                            self.loose
                                .push((Loose::Chance, format!("where {who} is shuffled to")));
                            order.push(*o);
                        }
                    }
                    // CR 701.20d–e: cards that were looked at are new objects once reordered. Here
                    // they keep their number, so what a name and a number mean is noted.
                    let seen = |e: &Event| {
                        let of = order.first().map(|o| g.obj(*o).zone);
                        matches!(e, Event::Searched { library, .. } if of == Some(Zone::Library(*library)))
                    };
                    let seen = matches!(c, Chance::Bottom { .. })
                        || g.turn_events.iter().chain(&g.events).any(seen);
                    if seen {
                        self.names.renewed(g, &order);
                    }
                    Answer::Entities(order.into_iter().map(Entity::Object).collect())
                }
                (Chance::Die { .. }, Topic::Die, Said::Number(n)) => Answer::Number(*n),
                // (Said as a number from 1 to 6, chaos the fifth and planeswalking the last.)
                (Chance::PlanarDie, Topic::Die, Said::Number(n)) => Answer::Number(match n {
                    6 => 1,
                    5 => 2,
                    _ => 3,
                }),
                (Chance::Coin, Topic::Coin, Said::Yes) => Answer::Bool(true),
                (Chance::Coin, Topic::Coin, Said::No) => Answer::Bool(false),
                (Chance::Pick { from, n }, Topic::Random, Said::Pick(v)) => {
                    let Ok(mut v) = self.picked(g, v) else {
                        continue;
                    };
                    if !v.iter().all(|e| from.contains(e)) {
                        continue;
                    }
                    let mut used = vec![i];
                    let q = self.queues.get(&k).cloned().unwrap_or_default();
                    for (j, e) in q.iter().enumerate().skip(i + 1) {
                        if v.len() >= *n {
                            break;
                        }
                        if let What::Do(Move::Say(Topic::Random, Said::Pick(w))) = &e.what {
                            if let Ok(w) = self.picked(g, w) {
                                v.extend(w);
                                used.push(j);
                            }
                        }
                    }
                    if v.len() != *n {
                        self.fail(g, format!("{n} are chosen at random, {} said", v.len()));
                        return None;
                    }
                    let q = self.queues.get_mut(&k)?;
                    for j in used.into_iter().rev() {
                        q.remove(j);
                    }
                    return Some(Answer::Entities(v));
                }
                (Chance::Number { from }, Topic::Random, Said::Number(n)) if from.contains(n) => {
                    Answer::Number(*n)
                }
                _ => continue,
            };
            self.queues.get_mut(&k)?.remove(i);
            return Some(a);
        }
        self.loose.push((
            Loose::Chance,
            format!("{} {}", self.at(g), brief(&format!("{c:?}"), 100)),
        ));
        None
    }
}

/// Whether an answer is of the kind a question asks for, though it isn't an answer to it.
fn says_it(d: &Decision, m: &Move) -> bool {
    let Move::Say(_, said) = m else { return false };
    match d {
        Decision::ChooseOption { .. } | Decision::NameCard { .. } => matches!(said, Said::Word(_)),
        _ => false,
    }
}

/// The option that is a type of mana, by its letter.
fn mana_option(options: &[String], letter: &str) -> Option<usize> {
    let word = match letter {
        "W" => "white",
        "U" => "blue",
        "B" => "black",
        "R" => "red",
        "G" => "green",
        _ => "colorless",
    };
    let sym = format!("{{{letter}}}");
    let is = |o: &String| o.eq_ignore_ascii_case(word) || *o == sym || o == letter;
    options.iter().position(is).or_else(|| {
        let mut v = (0..options.len())
            .filter(|i| options[*i].contains(&sym) || options[*i].to_lowercase().contains(word));
        let first = v.next()?;
        v.next().is_none().then_some(first)
    })
}

/// Whether the name of a target says what the text of a question does.
fn slot_says(name: &str, text: &str) -> bool {
    let n = text::plain(name, &[]).to_lowercase();
    let opponents = ["you don't control", "an opponent controls", "opponent"];
    match n.as_str() {
        "mine" | "yours" => text.contains("you control"),
        "theirs" => opponents.iter().any(|o| text.contains(o)),
        "victim" | "other" => text.contains("other") || opponents.iter().any(|o| text.contains(o)),
        n => {
            let base = n.split('#').next().unwrap_or(n);
            base.len() > 3 && text.contains(base.trim_end_matches('s'))
        }
    }
}
