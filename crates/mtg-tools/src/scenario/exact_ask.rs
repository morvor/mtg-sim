//! The agents of a [`Timeline`](super::timeline::Timeline)'s players. Each question with a
//! choice takes its answer from the timeline: what goes with the action being taken, else the
//! player's next entry of that turn and step that answers such a question. A question without
//! one is a failure, as is a refused answer the game would have taken.

use super::ask::{brief, misfit};
use super::exact::{same_cost, same_word, Names};
use super::run::Loose;
use super::text;
use super::timeline::*;
use super::ways;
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
    /// Whether the sources that pay for it are said with it.
    pub pays: bool,
    /// Whether it's a mana ability, and `made` what it makes.
    pub mana: bool,
}

/// A source of mana that a player's next answers say for a payment that is no action of
/// theirs: the entry's reference, what it named then, and from which event of the turn on it
/// may be used.
#[derive(Clone, Debug)]
pub struct Lent {
    pub seat: usize,
    pub of: Ref,
    pub id: ObjectId,
    pub since: usize,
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

/// What is said for each player's moments.
pub type Queues = BTreeMap<Key, Vec<Entry>>;

/// Among the slots whose targets are known: that a set of targets that must be refused is played
/// as the answer.
pub const ALONE: &str = "(refused)";

#[derive(Clone, Default)]
pub struct State {
    pub names: Names,
    /// The dungeons each player brought, if that is said.
    pub dungeons: Vec<Option<Vec<String>>>,
    pub queues: Queues,
    pub doing: Option<Doing>,
    /// In an attempt at something refused: what was in doubt about it.
    pub attempt: Option<Vec<String>>,
    /// Whether anything was in such an attempt.
    pub doubted: bool,
    /// Why it can't be done.
    pub impossible: Option<String>,
    /// Who is asked now.
    pub asked: usize,
    /// The question that was last answered, if that was with a yes to an offer.
    pub agreed: Option<String>,
    pub failures: Vec<String>,
    /// How many entries there still were at the first of them.
    pub left: usize,
    pub loose: Vec<(Loose, String)>,
    pub trace: Vec<String>,
    /// A question that only something the format can't say answers.
    pub unread: Option<String>,
    pub mana: Arc<Mutex<ManaFrom>>,
    /// The sources said for actions since the last priority, which must all be used.
    pub sources: Vec<(PlayerId, ObjectId)>,
    pub lent: Vec<Lent>,
    /// Whether all sources said in a row are for one payment, once that was a question.
    pub nested: Option<bool>,
    /// Sources a player pays from, once how much they could pay has been compared: that is with
    /// all they have.
    pub held: Vec<(PlayerId, ObjectId)>,
    /// What has made mana since the last priority as an entry said.
    pub paid: Vec<ObjectId>,
    /// The turn, and how many of its events had happened, at the last priority.
    pub seen: (u32, usize),
    /// Whether the entry being compared is of what must be refused.
    pub refusing: bool,
    /// Whether the question has one answer only.
    pub one_way: bool,
    /// Entries used along with the one that fits, by their places.
    pub also: Vec<usize>,
    /// For each question only this engine asks, the place among its answers of the one to
    /// give (the default, if none is said).
    pub picks: Vec<usize>,
    /// How many answers each such question so far has, and what it is.
    pub ways: Vec<(usize, String)>,
    /// What an answer said that a question with one answer didn't allow: if nothing else asks
    /// for it, the game and the scenario differ.
    pub contradicted: Vec<(Key, What, String)>,
    /// Answers that have been compared with what the game did and wait for another question they
    /// may be about.
    pub used: Vec<(Key, What)>,
    /// An answer the format has no words for that nobody asked for.
    pub unread_left: Option<String>,
    /// The targets answered since the last priority, by the spell or ability they're of.
    pub targets: Vec<(ObjectId, Vec<Entity>)>,
    /// Likewise each X.
    pub xs: Vec<(ObjectId, i64)>,
    /// Which slot of an answer was for which target, where only one could be.
    pub slots: Vec<(String, String)>,
    /// The same of an earlier play: what is refused may name them the wrong way round.
    pub known: Vec<(String, String)>,
    /// How many choices the game had changed at the last priority.
    pub changed: u32,
    /// How many sources of mana were said that no payment had a use for.
    pub spare: usize,
    /// What an offer that was taken was of, if what it's done with is the next question.
    pub offer: Option<ObjectId>,
    /// The offer a player has just declined.
    pub declined: Option<(usize, String)>,
    /// What isn't to be offered, where the game asks about one object after another: those of
    /// them it hasn't asked about, and what is said.
    pub barred: Vec<(Vec<Entity>, String)>,
    /// How many clauses that aren't chosen come before those of a question with these options.
    pub clauses: Vec<(Vec<String>, usize)>,
    /// The dungeon each number is, as far as they've been chosen.
    pub dungeon_of: BTreeMap<usize, String>,
    /// Nothing is left of the timeline but what it never came to, and something else is asked.
    pub over: bool,
    /// Answers left behind as their player acted again, though a check stood between: it's
    /// for the time after they've been asked for, so they must be.
    pub passed: Vec<(Key, What)>,
    /// The sets of targets that must be refused, but that no question refused alone.
    pub sets: Vec<(Key, What)>,
    /// What the present time travel has asked about.
    pub timed: Vec<String>,
    /// Every source of mana the timeline has named.
    pub sourced: Vec<ObjectId>,
    /// What had its player search last, if an answer has said all that is found.
    pub searched: Option<(Key, ObjectId)>,
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a question for a target instead of another one begins with.
const ANOTHER_TARGET: &str = "New target instead of ";

/// The question which land to tap for what another player is made to cast.
const LAND_TO_TAP: &str = "Choose a land to tap for mana";

/// Marks targets that a copy keeps: whether to change each may be asked, or not.
pub const KEPT: &str = "kept: ";

/// The questions in which order several cards are cast or played.
const CASTS: &[&str] = &["Order the spells to cast", "Order to play the cards"];

/// The question whether to choose new targets for a copy at all.
const NEW_TARGETS: &str = "Choose new targets for the copy?";

/// The only legal declaration of attackers or blockers.
fn one_declaration(g: &Game, d: &Decision) -> Option<Answer> {
    let mut v = declarations(g, d, false)?;
    v.pop().filter(|_| v.is_empty())
}

/// The legal declarations of attackers or blockers that can be paid for: two of them at most, if
/// not all are asked for. `None`: it's another question, or there are too many to try.
fn declarations(g: &Game, d: &Decision, all: bool) -> Option<Vec<Answer>> {
    let most = if all { 64 } else { 2 };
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
            let v = v
                .by_ref()
                .filter(|w| combat::attack_declaration_legal(g, options, w) && w.iter().all(pays));
            Some(v.take(most).map(Answer::Attackers).collect())
        }
        // (One attacker for each blocker: more is a choice anyway.)
        Decision::DeclareBlockers { options } => {
            let mut v = ways(options)?.into_iter();
            let pays = |(id, to): &(ObjectId, ObjectId)| {
                let p = g.obj(*id).controller;
                combat::block_cost_for(g, *id, &[*to])
                    .is_none_or(|c| g.can_pay_cost(p, &c, Some(*id), &Ctx::new(Some(*id), p)))
            };
            let v = v
                .by_ref()
                .filter(|w| combat::block_declaration_legal(g, options, w) && w.iter().all(pays));
            Some(v.take(most).map(Answer::Blockers).collect())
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

/// Whether the number of a card's modes to choose is an X ("Choose X.").
fn chooses_x(g: &Game, id: ObjectId) -> bool {
    let of = |f: &mtg_engine::card::FaceDef| f.chars.rules_text.contains("Choose X.");
    let card = g.obj(id).card.as_ref();
    card.is_some_and(|c| c.faces.iter().any(of))
}

/// Whether a question is for all the spells that are cast one after another, each of them an
/// answer of its own in the scenarios, between what is chosen as they're cast.
fn casts_many(d: &Decision) -> bool {
    matches!(d, Decision::ChooseEntities { prompt, max, .. }
        if *max > 1 && prompt.starts_with("You may cast any number of "))
}

/// Whether a question is for the rest of what the scenarios say: they name what is kept ("...,
/// then sacrifices the rest"), or what isn't ("Put one back and the rest into that player's
/// graveyard").
fn is_for_the_rest(g: &Game, d: &Decision) -> bool {
    let Decision::ChooseEntities {
        source: Some(id),
        prompt,
        ..
    } = d
    else {
        return false;
    };
    let words = match prompt.as_str() {
        "Choose permanents to sacrifice" => "sacrifices the rest",
        "Choose cards to take" => "Put one back and the rest into that player's graveyard",
        _ => return false,
    };
    let of = |f: &mtg_engine::card::FaceDef| f.chars.rules_text.contains(words);
    let card = g.obj(behind(g, *id)).card.as_ref();
    card.is_some_and(|c| c.faces.iter().any(of))
}

/// Whether an object has a cost of any number of things: how many is asked first.
fn costs_any_number(g: &Game, id: ObjectId) -> bool {
    let costs = |l: &str| {
        let cost = match l.strip_prefix("As an additional cost to cast ") {
            Some(c) => c,
            None => l.split_once(": ").map_or("", |(c, _)| c),
        };
        cost.to_lowercase().contains("any number of ")
    };
    let of = |f: &mtg_engine::card::FaceDef| f.chars.rules_text.lines().any(costs);
    let card = g.obj(behind(g, id)).card.as_ref();
    card.is_some_and(|c| c.faces.iter().any(of))
}

/// What the question begins with which of an effect's creatures fights another one.
const FIGHTS: &str = "Choose what fights ";

/// The question what an attacking creature attacks instead.
const RESELECTS: &str = "Reselect what this creature is attacking";

/// Which way a creature goes that a card has divided in two piles.
const SIDES: &str = ": left or right?";

/// What the question which creatures band with another one begins with.
const BANDS: &str = "Choose attacking creatures to band with ";

/// What the questions about choosing new targets begin with.
pub fn retargets(prompt: &str) -> bool {
    prompt == NEW_TARGETS
        || prompt.starts_with("You may choose new targets for ")
        || prompt.starts_with("You may change any targets of ")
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
pub fn pays_with(prompt: &str) -> bool {
    let p = prompt.to_lowercase();
    let ways = ["convoke", "improvise", "waterbend", "delve", "harmonize"];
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
    /// It says a part of the only answer, or is about another question.
    Part,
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
        if let (Decision::ChooseX { source, .. }, Answer::Number(x)) = (d, &a) {
            s.xs.push((*source, *x));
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
        s.lend(g);
        a
    }

    fn scripts_chance(&self) -> bool {
        true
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
        if s.unread.is_some() || s.impossible.is_some() {
            return;
        }
        // (What a player says where there is one choice only is that choice.)
        let seat = s.speaker(g, self.seat, d);
        let used = match s.repeated(g, seat, d) {
            true => None,
            false => s.scheduled(g, seat, d, Ask::OneWay),
        };
        let line = format!(
            "T{} {:?} P{} only choice {} (said: {used:?})",
            g.turn.number,
            g.turn.step,
            self.seat,
            brief(&format!("{d:?}"), 300)
        );
        s.trace.push(line);
        s.lend(g);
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

/// Whether an entry says a source of mana for a payment, or that no more are used.
fn says_source(w: &What) -> bool {
    matches!(
        w,
        What::Do(Move::Say(
            Topic::ManaSource | Topic::MoreMana,
            Said::Pick(_) | Said::Nothing
        ))
    )
}

/// Whether an entry says that a payment uses no more sources.
fn ends_payment(w: &What) -> bool {
    says_source(w) && matches!(w, What::Do(Move::Say(_, Said::Nothing)))
}

/// Whether an entry may say what the mana ability of a source costs or makes, between the sources
/// of a payment.
fn of_source(w: &What) -> bool {
    matches!(w, What::Do(Move::Say(t, s)) if match t {
        Topic::Sacrifice | Topic::Discard | Topic::Counters | Topic::ManaType => true,
        Topic::Option => matches!(s, Said::Places(p, _) if p == "ChooseManaYield"),
        Topic::Choose => matches!(s, Said::Pick(_)),
        _ => false,
    })
}

/// How many events this turn has had.
pub fn events(g: &Game) -> usize {
    g.turn_events.len() + g.events.len()
}

/// What has made mana since that many events of the turn had happened.
pub fn made_mana(g: &Game, since: usize) -> Vec<ObjectId> {
    let all = g.turn_events.iter().chain(&g.events).skip(since);
    all.filter_map(|e| match e {
        Event::ManaAbilityAdded { obj, .. } | Event::TappedForMana { obj, .. } => Some(*obj),
        Event::ManaAdded { source, .. } => *source,
        _ => None,
    })
    .collect()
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

/// The most of what is asked for.
fn max_of(d: &Decision) -> usize {
    match d {
        Decision::ChooseEntities { max, .. } => *max as usize,
        _ => 1,
    }
}

/// Whether this is what is found in a library that is searched.
fn searches(d: &Decision) -> bool {
    matches!(d, Decision::ChooseEntities { prompt, .. } if prompt.starts_with("Search"))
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
        self.attempt.is_some()
    }

    fn at(&self, g: &Game) -> String {
        format!("T{} {:?}", g.turn.number, g.turn.step)
    }

    pub fn fail(&mut self, g: &Game, what: String) {
        let at = self.at(g);
        if self.failures.is_empty() {
            self.left = self.queues.values().map(Vec::len).sum();
        }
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

    /// An illegal attack or block said twice, whereupon the scenarios' program makes the least
    /// one that is legal: both are refused here too. Whether that was so.
    fn repeated(&mut self, g: &Game, me: usize, d: &Decision) -> bool {
        let k = key(g, me);
        let q = self.queues.get(&k).map(Vec::as_slice).unwrap_or(&[]);
        let of = |e: &Entry| match (&e.what, d) {
            (What::Do(m @ Move::Attack(_)), Decision::DeclareAttackers { .. })
            | (What::Do(m @ Move::Block(_)), Decision::DeclareBlockers { .. }) => Some(m.clone()),
            _ => None,
        };
        let mut all = q.iter().enumerate().filter_map(|(i, e)| Some((i, of(e)?)));
        let (Some((i, m)), Some((j, n))) = (all.next(), all.next()) else {
            return false;
        };
        if m != n {
            return false;
        }
        self.also.clear();
        self.refusing = true;
        let Fit::Illegal(why) = self.fit(g, &k, i, d, &m) else {
            return false;
        };
        if let Some(q) = self.queues.get_mut(&k) {
            q.remove(j);
            q.remove(i);
        }
        self.trace
            .push(format!("refused twice, as the legal one is made: {why}"));
        true
    }

    fn answer(&mut self, g: &Game, me: usize, d: &Decision) -> Answer {
        if self.unread.is_some() || self.impossible.is_some() {
            return Answer::Default;
        }
        let me = self.speaker(g, me, d);
        self.asked = me;
        self.ask_of(g, d);
        self.compare(g, me, d);
        self.offer = None;
        let declined = self.declined.take();
        if self.repeated(g, me, d) {
            let mut all = declarations(g, d, true).unwrap_or_default();
            all.sort_by_key(|a| match a {
                Answer::Attackers(v) => v.len(),
                Answer::Blockers(v) => v.len(),
                _ => 0,
            });
            let i = match all.len() {
                0 | 1 => 0,
                n => self.way(n, Loose::Question, "the least legal declaration".into()),
            };
            return all.get(i).cloned().unwrap_or(Answer::Default);
        }
        let agreed = self.agreed.take();
        if let Some(a) = self.helpers(g, me, d) {
            return a;
        }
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
            match (d, &a) {
                (Decision::YesNo { prompt, .. }, Answer::Bool(true)) => {
                    self.agreed = Some(prompt.clone());
                }
                (Decision::YesNo { prompt, .. }, Answer::Bool(false)) => {
                    self.declined = Some((me, prompt.clone()));
                }
                _ => {}
            }
            return a;
        }
        // (The same offer of another object to change a die: declined once for both of them.)
        if let (Decision::YesNo { prompt, .. }, Some((p, said))) = (d, &declined) {
            let die = prompt.contains(": use it on the die ");
            if die && *p == me && said == prompt && !self.trying() {
                let what = brief(&format!("declined before: {prompt}"), 300);
                self.loose.push((Loose::Question, what));
                self.declined = declined;
                return Answer::Bool(false);
            }
        }
        self.unanswered(g, me, d)
    }

    /// The object a question asks about, one after another, is one that is offered.
    fn ask_of(&mut self, g: &Game, d: &Decision) {
        let prompt = match d {
            Decision::YesNo { prompt, .. }
            | Decision::ChooseOption { prompt, .. }
            | Decision::ChooseNumber { prompt, .. } => prompt,
            _ => return,
        };
        for (left, _) in &mut self.barred {
            left.retain(|e| match e {
                Entity::Object(o) => !names_in(g, prompt, *o),
                Entity::Player(p) => !players_in(prompt).any(|n| n == p.idx()),
            });
        }
    }

    /// What was not to be offered and has been asked about, one after another, all of it.
    pub fn not_barred(&mut self, g: &Game) {
        for (left, what) in std::mem::take(&mut self.barred) {
            match left.is_empty() {
                true => self.fail(g, format!("isn't refused: {what}")),
                false => {
                    self.trace.push(format!("refused, as said: {what}"));
                    self.loose.push((Loose::Refusal, what));
                }
            }
        }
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
        // (An order said before it that nothing asked for.)
        let order = |e: &Entry| {
            matches!(
                e.what,
                What::Do(Move::Say(Topic::Order | Topic::OrderObjects, _))
            )
        };
        let n = q.iter().take_while(|e| order(e)).count();
        let asks = match q.get(n).map(|e| &e.what) {
            Some(What::Check(Fact::Question(a))) if n > 0 => self.allows(g, d, a).is_some(),
            _ => false,
        };
        if let Some(q) = self.queues.get_mut(&k).filter(|_| asks) {
            let gone = q.drain(..n).map(|e| brief(&format!("{:?}", e.what), 200));
            let gone: Vec<_> = gone.map(|w| (Loose::Order, w)).collect();
            self.loose.extend(gone);
        }
        let next = |s: &Self| Some(s.queues.get(&k)?.get(i)?.what.clone());
        let Some(What::Check(Fact::Question(a))) = next(self) else {
            return;
        };
        let Some(same) = self.allows(g, d, &a) else {
            return;
        };
        self.compared(&Fact::Question(a), &same);
        if let Err(e) = same {
            self.fail(g, e);
        }
        self.queues.get_mut(&k).map(|q| q.remove(i));
        if !self.asks_greatest(&k) {
            let mut m = lock(&self.mana);
            for (p, id) in self.held.drain(..) {
                m.entry(p).or_default().push(id);
            }
        }
        // (The zones looked at with it are of this moment.)
        while let Some(What::Check(f @ Fact::Zone(..))) = next(self) {
            let same = super::exact::fact(g, &self.names, &f);
            self.compared(&f, &same);
            if let Err(e) = same {
                self.fail(g, e);
            }
            self.queues.get_mut(&k).map(|q| q.remove(i));
        }
    }

    /// Whether an answer has been compared with what the game did.
    pub fn is_used(&self, k: &Key, w: &What) -> bool {
        self.used.iter().any(|(at, x)| at == k && x == w)
    }

    /// Says in the trace that something was checked.
    pub fn compared(&mut self, f: &Fact, how: &Result<(), String>) {
        let how = how.as_ref().map_or("differs", |()| "holds");
        let f = brief(&format!("{f:?}"), 300);
        self.trace.push(format!("checked: {f}: {how}"));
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
            ) => compare("what may be chosen", of, &self.with_present(g, d, of, candidates)).and_then(|()| {
                let all = candidates.len() as u32;
                // (Not to choose any was an offer of its own here.)
                let offered = self.offer.is_some() && self.offer == source_of(d);
                let min = &if offered && *least == Some(0) { 0 } else { *min };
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
            (
                Decision::OptionalCost {
                    repeatable: true,
                    min,
                    max,
                    ..
                },
                Asked::Number { least, most },
            ) => {
                let max = max.map(i64::from);
                match *least == i64::from(*min) && (most.is_none() || *most == max) {
                    true => Ok(()),
                    false => Err(format!(
                        "the numbers to choose from: expected {least} to {most:?}, got {min} to {max:?}"
                    )),
                }
            }
            _ => return None,
        })
    }

    /// What may be chosen, with the target that would stay where another one may be chosen
    /// instead, if that is said.
    fn with_present(&self, g: &Game, d: &Decision, said: &[Ref], v: &[Entity]) -> Vec<Entity> {
        let mut v = v.to_vec();
        if let Decision::ChooseTargets { source, text, .. } = d {
            if text.starts_with(ANOTHER_TARGET) {
                let now = targets_now(g, *source);
                let said = said.iter().filter_map(|r| self.names.find(g, r));
                v.extend(said.filter(|e| now.contains(e)));
            }
        }
        v
    }

    /// Which of several answers to give where the scenario doesn't tell them apart.
    pub fn way(&mut self, n: usize, kind: Loose, what: String) -> usize {
        self.loose.push((kind, what.clone()));
        self.another_way(n, what)
    }

    /// Likewise for a doubt of the runner's own.
    pub fn another_way(&mut self, n: usize, what: String) -> usize {
        // (What must be refused is tried in one way only: that it can't be done in another says
        // nothing.)
        if let Some(doubts) = &mut self.attempt {
            doubts.push(what);
            return 0;
        }
        let i = self.picks.get(self.ways.len()).copied().unwrap_or(0);
        self.ways.push((n, what));
        i.min(n.saturating_sub(1))
    }

    /// Whether an entry says how often a kicker cost is paid.
    fn says_kicker(&self, k: &Key, i: usize) -> bool {
        let e = self.queues.get(k).and_then(|q| q.get(i));
        e.is_some_and(|e| {
            matches!(
                e.what,
                What::Do(Move::Say(Topic::OptionalCost, Said::Number(_)))
            )
        })
    }

    /// Whether the player's next answers say which of the costs of an action they pay.
    pub fn says_cost(&self, k: &Key) -> bool {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let mut now = q.iter().take_while(|e| !takes_priority(&e.what));
        now.any(|e| matches!(e.what, What::Do(Move::Say(Topic::Cost, Said::Places(..)))))
    }

    /// Which of the costs of an action the player pays, by its place, if their next answers say
    /// it: that answer is used.
    pub fn which_cost(&mut self, k: &Key) -> Option<usize> {
        let q = self.queues.get_mut(k)?;
        let end = q.iter().position(|e| takes_priority(&e.what));
        let cost = |e: &Entry| match &e.what {
            What::Do(Move::Say(Topic::Cost, Said::Places(_, v))) => v.first().copied(),
            _ => None,
        };
        let mut all = q.iter().take(end.unwrap_or(q.len())).enumerate();
        let (i, n) = all.find_map(|(i, e)| Some((i, cost(e)?)))?;
        q.remove(i);
        Some(n)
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
        // (Asked here for each place or kind of card.)
        let of = source_of(d).map(|o| (key(g, me), o));
        if of.is_some() && of == self.searched && searches(d) {
            let none = Answer::Entities(vec![]);
            if unfit(g, d, &none).is_none() {
                return none;
            }
        }
        // What only this engine asks: the order of things the sources of scenarios don't
        // think matters, and which mana pays for what.
        let what = brief(&format!("{d:?}"), 300);
        if let Some((kind, v)) = ways::silent(d) {
            let i = match self.trying() {
                true => 0,
                false => self.way(v.len(), kind, what),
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
            if let Some(v) = ways::unread(&p, d).filter(|_| !self.trying()) {
                let is = |e: &Entry| matches!(&e.what, What::Do(Move::Say(_, Said::Unread(x))) if *x == p);
                if let Some(q) = self.queues.get_mut(&k) {
                    if let Some(i) = q.iter().position(is) {
                        q.remove(i);
                        self.unread_left = Some(format!("answer {p}"));
                        let i = self.way(v.len(), Loose::Listed, format!("{p}: {what}"));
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
        // (Which pile each creature is in is an answer about the piles there.)
        if matches!(d, Decision::ChooseOption { prompt, .. } if prompt.ends_with(SIDES)) {
            self.unread = Some("answer ChoosePile of the left and the right one".into());
            return Answer::Default;
        }
        // (The timeline is over, and there's something in it that the game never came to: that
        // is what differs.)
        let missed = |e: &Entry| {
            !matches!(
                e.what,
                What::Do(Move::Say(..)) | What::Check(Fact::Question(_))
            )
        };
        let mut left = self.queues.iter().filter(|(_, q)| !q.is_empty());
        if left.clone().all(|(at, _)| (at.0, at.1) < (k.0, k.1))
            && left.any(|(_, q)| q.iter().any(missed))
        {
            self.over = true;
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
            Decision::ChooseModes { .. } => {
                let m = c.modes.take()?;
                Some(fits(Answer::Indices(m)))
            }
            // ("Choose X": as many modes as are said.)
            Decision::ChooseX { source, .. } if c.x.is_none() && chooses_x(g, *source) => {
                let n = c.modes.as_ref()?.len() as i64;
                Some(fits(Answer::Number(n)))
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
            } if name.contains("one or more") || of_any_number(name) && !self.other_x(g, d) => {
                let x = c.x.take()?;
                Some(fits(Answer::Number(x)))
            }
            Decision::ChooseCastingMethod { options, .. } => {
                let way = c.way.take()?;
                let is = |o: &String| match way.is_empty() {
                    true => o.to_lowercase().contains("mana cost"),
                    false => o.to_lowercase().contains(&way),
                };
                // (The keyword may be there twice, for different costs.)
                let costs = |o: &String| {
                    let own = o.find('{').map(|i| &o[i..]);
                    own.is_some_and(|own| c.cost.as_ref().is_some_and(|c| same_cost(own, c)))
                };
                let i = options.iter().position(|o| is(o) && costs(o));
                let all = (0..options.len()).filter(|i| is(&options[*i]));
                let all: Vec<usize> = all.collect();
                let i = match (i, all.len()) {
                    (Some(i), _) => i,
                    (None, 0) => return None,
                    (None, 1) => all[0],
                    (None, n) => all[self.another_way(n, format!("which of the ways {way:?}"))],
                };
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
            // (What it makes may be said again, once that has changed.)
            Decision::ChooseOption { prompt, .. }
                if prompt.contains("mana type") && self.says_yield(g) =>
            {
                None
            }
            Decision::ChooseOption { options, .. } => {
                // (A group for each ability, empty where there's no choice of mana.)
                let empty = c.yields.iter().take_while(|y| y.is_empty()).count();
                if empty > 0 && empty == c.yields.len() {
                    // (The mana of no mana: any will do.)
                    return mana_option(options, "G").map(|i| Ok(Answer::Index(i)));
                }
                c.yields.drain(..empty);
                // (All it makes at once: "Add {W}{U}".)
                if let Some(i) = mana_group(options, c.yields.first()?) {
                    c.yields.remove(0);
                    return Some(fits(Answer::Index(i)));
                }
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

    /// What pays for a spell beside mana (convoke and the like): those of the sources said that
    /// make no mana themselves.
    fn helpers(&mut self, g: &Game, me: usize, d: &Decision) -> Option<Answer> {
        let Decision::ChooseEntities {
            prompt,
            candidates,
            max,
            ..
        } = d
        else {
            return None;
        };
        if !pays_with(prompt) {
            return None;
        }
        let makes = |id: ObjectId| {
            let a = &g.obj(id).chars.abilities;
            a.iter().any(|a| a.is_mana_ability())
        };
        let helps = |id: ObjectId| candidates.contains(&Entity::Object(id)) && !makes(id);
        let p = PlayerId(me as u8);
        let own = self.sources.iter().filter(|(x, id)| *x == p && helps(*id));
        let mut v: Vec<ObjectId> = own.map(|(_, id)| *id).collect();
        self.sources.retain(|(x, id)| *x != p || !v.contains(id));
        let lent = self.lent.iter().filter(|l| l.seat == me && helps(l.id));
        let lent: Vec<Lent> = lent.cloned().collect();
        for l in lent {
            self.said(g, &l);
            v.push(l.id);
        }
        if v.is_empty() {
            return None;
        }
        let mut v: Vec<Entity> = v.into_iter().map(Entity::Object).collect();
        self.pays_too(g, prompt, candidates, *max, &mut v);
        let a = Answer::Entities(v);
        if let Some(e) = misfit(d, &a) {
            let what = format!("{e}: {}", brief(&format!("{a:?} for {d:?}"), 300));
            match self.trying() {
                true => self.impossible = Some(what),
                false => self.fail(g, what),
            }
            return Some(Answer::Default);
        }
        Some(a)
    }

    /// The one thing that may pay for the rest of a cost isn't said, nor are those that are all
    /// needed for it.
    fn pays_too(&mut self, g: &Game, prompt: &str, all: &[Entity], max: u32, v: &mut Vec<Entity>) {
        let more = all.iter().filter(|c| !v.contains(c)).copied();
        let more: Vec<Entity> = more.collect();
        if more.is_empty() || v.len() >= max as usize {
            return;
        }
        let what = format!("what else {prompt:?} takes");
        let each = more.iter().take(6).map(|e| vec![*e]);
        let all = more.len() > 1 && v.len() + more.len() <= max as usize;
        let all = all.then(|| more.clone());
        let ways: Vec<Vec<Entity>> = std::iter::once(vec![]).chain(each).chain(all).collect();
        for e in &ways[self.another_way(ways.len(), what)] {
            let what = format!("{} also: {prompt}", self.names.show(g, *e));
            self.loose.push((Loose::Payment, what));
            v.push(*e);
        }
    }

    /// Whether something on the stack doesn't have the targets chosen for it, as those didn't
    /// go together or others had to be chosen (CR 601.2c), or another choice of several things
    /// was changed by the game for such a reason.
    pub fn not_aimed(&mut self, g: &Game) -> Option<String> {
        let all = std::mem::take(&mut self.targets);
        let xs = std::mem::take(&mut self.xs);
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
        // (An X that the costs or targets don't allow is another one then.)
        let now = |id: ObjectId| {
            let there = g.stack.contains(&id);
            let s = there.then(|| g.obj(id).stack.as_ref()).flatten();
            s.and_then(|s| s.x).map(i64::from)
        };
        let other = xs.iter().find(|(id, x)| now(*id).is_some_and(|n| n != *x));
        other.map(|(_, x)| format!("X can't be {x}"))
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
        let found = self.slot_of(g, slots, d);
        // (What is refused may have them the wrong way round: it tells nothing.)
        if let (Ok(v), Decision::ChooseTargets { text, .. }) = (&found, d) {
            if let ([i], false) = (v.as_slice(), self.trying() || self.refusing) {
                let of = (slots[*i].0.clone(), for_all(text).to_string());
                if !self.slots.contains(&of) {
                    self.slots.push(of);
                }
            }
        }
        found
    }

    fn slot_of(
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
        // (A question for each player: "(for P2)".)
        let of = text
            .rsplit_once("(for P")
            .and_then(|(_, n)| n.strip_suffix(')'));
        let of = of.map(|n| format!("#player{n}"));
        let of = of.filter(|end| slots.iter().any(|(n, _)| n.ends_with(end)));
        let could: Vec<usize> = (0..slots.len())
            .filter(|i| of.as_ref().is_none_or(|end| slots[*i].0.ends_with(end)))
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
        // (What is refused may have the right targets the wrong way round.)
        let alone = self.known.iter().any(|(n, _)| n == ALONE);
        if alone || self.trying() || self.refusing {
            let of = for_all(text);
            let is = |n: &String| self.known.iter().any(|(k, t)| k == n && t == of);
            let mut all = (0..slots.len()).filter(|i| is(&slots[*i].0));
            if let (Some(i), None) = (all.next(), all.next()) {
                return match could.contains(&i) {
                    true => Ok(vec![i]),
                    false => Err(format!("can't target {:?} ({})", slots[i], brief(text, 80))),
                };
            }
        }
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
                let n = self.another_way(could.len(), what.clone());
                if n > 0 {
                    self.loose.push((Loose::Question, what));
                }
                Ok(vec![*n
                    .checked_sub(1)
                    .and_then(|n| others.get(n))
                    .unwrap_or(i)])
            }
            _ => {
                let i = self.way(could.len(), Loose::Question, what);
                Ok(vec![could[i]])
            }
        }
    }

    /// Takes the answer of the first entry of the moment that fits: one for this source, then
    /// one for no source in particular.
    fn scheduled(&mut self, g: &Game, me: usize, d: &Decision, ask: Ask) -> Option<Answer> {
        let k = key(g, me);
        let required = ask == Ask::Open;
        self.one_way = !required;
        let about = self.about(g, d);
        self.travels(&k, d);
        let mut refused: Option<Option<Topic>> = None;
        let mut illegal: Vec<(What, String)> = Vec::new();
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
                        (Fit::No, _) | (Fit::Part, true) => {}
                        (Fit::Part, false) => self.used.push((k, e.what.clone())),
                        (Fit::Illegal(w), true) => {
                            self.queues.get_mut(&k)?.remove(i);
                            self.passed.retain(|(at, _)| *at != k);
                            self.trace.push(format!("refused, as said: {w}"));
                            refused = Some(topic(m));
                            continue 'again;
                        }
                        (Fit::Illegal(w), false) if self.trying() => {
                            self.queues.get_mut(&k)?.remove(i);
                            self.impossible = Some(w);
                            return Some(Answer::Default);
                        }
                        (Fit::Illegal(w), false) => illegal.push((e.what.clone(), w)),
                        // (One object after another: those refused aren't to be among them.)
                        (Fit::Yes(_, Some(_)), true)
                            if required && self.one_after_another(g, d, m) =>
                        {
                            self.queues.get_mut(&k)?.remove(i);
                            self.ask_of(g, d);
                            continue 'again;
                        }
                        // (What is refused is the choice that comes after this one.)
                        (Fit::Yes(_, Some(_)), true) => {}
                        // (Whether targets go together is found out by choosing them.)
                        (Fit::Yes(..), true) if required && matches!(m, Move::Targets(_)) => {
                            let w = self.queues.get_mut(&k)?.remove(i).what;
                            self.sets.push((k, w));
                            continue 'again;
                        }
                        (Fit::Yes(..), true) if required => {
                            self.queues.get_mut(&k)?.remove(i);
                            let m = brief(&format!("{m:?}"), 200);
                            self.fail(g, format!("isn't refused: {m}"));
                            continue 'again;
                        }
                        (Fit::Yes(..), true) => {}
                        (Fit::Yes(a, rest), false) => {
                            if refused.is_some_and(|t| t != topic(m)) {
                                let m = brief(&format!("{m:?}"), 200);
                                self.fail(g, format!("what was refused is answered by {m}"));
                            }
                            if matches!(m, Move::Say(Topic::Search, _)) && searches(d) {
                                let of = source_of(d).filter(|_| rest.is_none());
                                self.searched = of.map(|o| (k, o));
                            }
                            let mut gone = std::mem::take(&mut self.also);
                            // (What came with it was worth waiting for.)
                            self.passed.retain(|(at, _)| *at != k);
                            // (What is left of it is for the same effect.)
                            let each =
                                |m: &Move| matches!(m, Move::Say(Topic::Members | Topic::Time, _));
                            let of = source_of(d).filter(|_| rest.as_ref().is_some_and(each));
                            let offer =
                                matches!((d, &a), (Decision::YesNo { .. }, Answer::Bool(true)));
                            self.offer = source_of(d).filter(|_| offer && rest.is_some());
                            let q = self.queues.get_mut(&k)?;
                            // (These would have been asked about in turn as well.)
                            let mut i = i;
                            if matches!(m, Move::Targets(_)) {
                                let set =
                                    |e: &Entry| matches!(e.what, What::Refuse(Move::Targets(_)));
                                for j in (0..i).rev().filter(|j| set(&q[*j])).collect::<Vec<_>>() {
                                    self.sets.push((k, q.remove(j).what));
                                    i -= 1;
                                    gone.iter_mut().filter(|x| **x > j).for_each(|x| *x -= 1);
                                }
                            }
                            // (None of what a check before it says may be chosen: that question
                            // isn't asked here.)
                            let none = matches!(m, Move::Say(_, Said::Pick(v)) if v.is_empty());
                            let asked = |e: &Entry| {
                                matches!(e.what, What::Check(Fact::Question(Asked::Among { .. })))
                            };
                            if required
                                && none
                                && matches!((d, &a), (Decision::YesNo { .. }, Answer::Bool(false)))
                                && q[..i].last().is_some_and(asked)
                            {
                                self.unread =
                                    Some("view Prompt of a question not asked here".into());
                                return Some(Answer::Default);
                            }
                            if let Some(id) = of {
                                q[i].source = Some(Names::id(&Entity::Object(id)));
                            }
                            match rest {
                                Some(m) => {
                                    q[i].what = What::Do(m);
                                    q[i].part = true;
                                }
                                None => gone.push(i),
                            }
                            gone.sort_unstable();
                            gone.dedup();
                            let gone = gone.into_iter().rev().map(|j| q.remove(j).what);
                            for w in gone.collect::<Vec<_>>() {
                                if let What::Refuse(m) = w {
                                    let m = brief(&format!("{m:?}"), 200);
                                    self.trace.push(format!("refused, as said: {m}"));
                                }
                            }
                            return Some(a);
                        }
                    }
                }
            }
            break;
        }
        if let Some((_, w)) = illegal.first().filter(|_| required) {
            self.fail(g, w.clone());
            return Some(Answer::Default);
        }
        // (It may be of a later question, if there is one.)
        let k = &k;
        let said = illegal.into_iter().map(|(m, why)| (*k, m, why));
        self.contradicted.extend(said);
        None
    }

    /// The time travel after this one asks about the same things again (CR 701.56a): what is
    /// left of the answer to this one is nothing then.
    fn travels(&mut self, k: &Key, d: &Decision) {
        let Decision::ChooseOption { prompt, .. } = d else {
            return;
        };
        if !prompt.starts_with("Time travel: ") {
            return;
        }
        if self.timed.contains(prompt) {
            self.timed.clear();
            let done = |e: &Entry| {
                e.part
                    && matches!(&e.what, What::Do(Move::Say(Topic::Time, Said::Amounts(v)))
                        if v.is_empty())
            };
            if let Some(q) = self.queues.get_mut(k) {
                q.retain(|e| !done(e));
            }
        }
        self.timed.push(prompt.clone());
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
        match (d, m) {
            // (Of a list of theirs with several things: not a question with one answer.)
            (_, Move::Say(_, Said::Places(..))) if self.one_way => Fit::No,
            (Decision::ChooseOption { options, .. }, Move::Say(_, Said::Places(p, v)))
                if p == "ChooseClause" && ways::listed(p, v, d).is_some() =>
            {
                self.clause(k, i, options, v, d)
            }
            (_, Move::Say(_, Said::Places(..))) if self.refusing => Fit::No,
            // ("You may choose one": which is the next answer.)
            (Decision::YesNo { prompt, .. }, Move::Say(Topic::Option, Said::Places(..)))
                if prompt.to_lowercase().contains("choose one")
                    || prompt.contains(" from outside the game or ") =>
            {
                // (Which one may be the answer after that.)
                let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
                let mut now = q.iter().take_while(|e| !takes_priority(&e.what));
                let names = |e: &Entry| {
                    let (What::Do(m) | What::Refuse(m)) = &e.what else {
                        return false;
                    };
                    matches!(m, Move::Say(Topic::Choose, Said::Pick(_)))
                };
                let named = prompt.contains(" from outside the game or ") && now.any(names);
                Fit::Yes(Answer::Bool(true), (!named).then(|| m.clone()))
            }
            // (Which of the costs is said before that it's paid. Each may be offered in turn:
            // "Pay {1}? If you don't, destroy it unless you pay 1 life".)
            (Decision::YesNo { prompt, .. }, Move::Say(Topic::Cost, Said::Places(p, v)))
                if self.pays_next(k, i) =>
            {
                match v.as_slice() {
                    [n] => self.one_of_costs(g, k, i, d, prompt, p, *n),
                    _ => Fit::No,
                }
            }
            // (What it's paid with is said by a later answer.)
            (Decision::ChooseEntities { candidates, .. }, Move::Say(Topic::Cost, _))
                if self.named_later(g, k, i, candidates) =>
            {
                Fit::No
            }
            (_, Move::Say(t, Said::Places(theirs, v))) => {
                let what = brief(&format!("{theirs} {v:?}: {d:?}"), 300);
                // (What each of an object's mana abilities can make is one list there.)
                let which = matches!(d, Decision::ChooseOption { prompt, .. }
                    if prompt == "Choose a mana ability to activate");
                if which && theirs == "ChooseManaYield" {
                    self.used.push((*k, What::Do(m.clone())));
                    return match ways::listed(theirs, v, d) {
                        Some(all) => {
                            let i = self.way(all.len(), Loose::Listed, what);
                            let a = all.into_iter().nth(i);
                            a.map_or(Fit::No, |a| Fit::Yes(a, Some(m.clone())))
                        }
                        None => Fit::No,
                    };
                }
                if let (
                    Decision::ChooseOption {
                        prompt, options, ..
                    },
                    [n],
                ) = (d, v.as_slice())
                {
                    match (theirs.as_str(), prompt.as_str()) {
                        ("ChooseRoom", "Choose the next room") => {
                            return self.room(g, k.2, options, *n)
                        }
                        ("ChooseDungeon", "Choose a dungeon") => {
                            return self.dungeon(options, *n, what)
                        }
                        _ => {}
                    }
                }
                if theirs == "ChooseManaYield" {
                    // (What it makes is this, not what was said of it.)
                    if let Some(a) = self.doing.as_mut().filter(|a| a.mana) {
                        a.made.clear();
                        a.left.yields.clear();
                    }
                }
                if let Some((all, rest)) = ways::next(theirs, v, d) {
                    let i = self.way(all.len(), Loose::Listed, what);
                    let rest = Move::Say(*t, Said::Places(theirs.clone(), rest.clone()));
                    let rest = (i == 0 && all.len() > 2).then_some(rest);
                    return match all.into_iter().nth(i) {
                        Some(a) => Fit::Yes(a, rest),
                        None => Fit::No,
                    };
                }
                let Some(all) = ways::listed(theirs, v, d) else {
                    return Fit::No;
                };
                let i = self.way(all.len(), Loose::Listed, what);
                all.into_iter()
                    .nth(i)
                    .map_or(Fit::No, |a| Fit::Yes(a, None))
            }
            // (Neither of the things to choose from.)
            (Decision::ChooseOption { options, .. }, Move::Say(Topic::Option, Said::Nothing)) => {
                let none = |o: &String| {
                    let o = o.to_lowercase();
                    o == "neither" || o.contains("nothing") || o.starts_with("don't")
                };
                let i = options.iter().position(none);
                match i {
                    Some(i) => Fit::Yes(Answer::Index(i), None),
                    None if self.refusing => Fit::Illegal("one has to be chosen".into()),
                    None => Fit::No,
                }
            }
            (Decision::YesNo { .. }, Move::Say(Topic::Option, Said::Nothing)) => {
                Fit::Yes(Answer::Bool(false), None)
            }
            // The zones to search: whether to search at all, then whether the library too.
            (Decision::YesNo { prompt, .. }, Move::Say(Topic::Zones, Said::Words(v))) => {
                let library = v.iter().any(|z| z == "Library");
                match prompt.as_str() {
                    "Search the library too?" => Fit::Yes(Answer::Bool(library), None),
                    p if p.starts_with("Search ") => {
                        Fit::Yes(Answer::Bool(!v.is_empty()), Some(m.clone()))
                    }
                    _ => Fit::No,
                }
            }
            (
                Decision::ChooseOption {
                    prompt, options, ..
                },
                Move::Say(Topic::Members, Said::Pick(v)),
            ) if options.len() == 2 && options[0] == "Friend" && options[1] == "Foe" => {
                let i = v.iter().position(|r| self.in_words(g, prompt, r));
                let mut rest = v.clone();
                if let Some(i) = i {
                    rest.remove(i);
                }
                let rest = Move::Say(Topic::Members, Said::Pick(rest));
                Fit::Yes(Answer::Index(usize::from(i.is_none())), Some(rest))
            }
            // ("... to that player or a planeswalker that player controls": which kind, then
            // which of them.)
            (Decision::ChooseOption { options, .. }, Move::Say(Topic::Members, Said::Pick(v)))
                if options.len() == 2 =>
            {
                let [r] = v.as_slice() else { return Fit::No };
                let what = |o: &String| o.contains("planeswalker") || o.contains("battle");
                let mut own = (0..2).filter(|i| what(&options[*i]));
                let (Some(own), None) = (own.next(), own.next()) else {
                    return Fit::No;
                };
                match self.is_player(g, r) {
                    true => Fit::Yes(Answer::Index(1 - own), None),
                    false => Fit::Yes(Answer::Index(own), Some(m.clone())),
                }
            }
            // (Asked of each creature that may begin a band.)
            (
                Decision::ChooseEntities {
                    source: Some(id),
                    prompt,
                    ..
                },
                Move::Say(Topic::Bands, Said::Groups(v)),
            ) if prompt.starts_with(BANDS) => {
                let own = |r: &Ref| self.names.find(g, r) == Some(Entity::Object(*id));
                let mut rest = v.clone();
                let i = v.iter().position(|b| b.iter().any(own));
                let mut mates = i.map_or(vec![], |i| rest.remove(i));
                mates.retain(|r| !own(r));
                match self.picked(g, &mates) {
                    Err(e) => Fit::Illegal(e),
                    Ok(w) => {
                        let rest = Move::Say(Topic::Bands, Said::Groups(rest));
                        legal(Answer::Entities(w), Some(rest))
                    }
                }
            }
            (_, Move::Say(Topic::Bands, _)) => Fit::No,
            // Each of those an effect goes over is asked about in turn here.
            (Decision::YesNo { prompt, .. }, Move::Say(Topic::Members, Said::Pick(v))) => {
                let i = v.iter().position(|r| self.in_words(g, prompt, r));
                let player = v.iter().any(|r| self.is_player(g, r));
                if i.is_none() && !in_words_any(g, prompt, player) {
                    return Fit::No;
                }
                let mut rest = v.clone();
                if let Some(i) = i {
                    rest.remove(i);
                }
                let rest = Move::Say(Topic::Members, Said::Pick(rest));
                Fit::Yes(Answer::Bool(i.is_some()), Some(rest))
            }
            (
                Decision::ChooseOption {
                    prompt, options, ..
                },
                Move::Say(Topic::Time, Said::Amounts(v)),
            ) if prompt.starts_with("Time travel: ") => {
                let i = v.iter().position(|(r, _)| self.in_words(g, prompt, r));
                let how = match i.map(|i| v[i].1) {
                    Some(0) => "Remove",
                    Some(_) => "Put",
                    None => "Neither",
                };
                let mut rest = v.clone();
                if let Some(i) = i {
                    rest.remove(i);
                }
                let rest = Move::Say(Topic::Time, Said::Amounts(rest));
                match options.iter().position(|o| o.starts_with(how)) {
                    Some(i) => Fit::Yes(Answer::Index(i), Some(rest)),
                    None => Fit::No,
                }
            }
            // Counters that come off: one by one, or first from what and then how many.
            (
                Decision::ChooseEntities { prompt, min, .. },
                Move::Say(Topic::Counters, Said::Amounts(v)),
            ) => {
                let mut v = v.clone();
                v.retain(|(_, n)| *n > 0);
                let who: Vec<Ref> = v.iter().map(|(r, _)| r.clone()).collect();
                let who = match self.picked(g, &who) {
                    Ok(w) => w,
                    Err(e) => return Fit::Illegal(e),
                };
                if who.is_empty() && *min > 0 {
                    return Fit::No;
                }
                if !prompt.contains("remove a counter from") {
                    return legal(Answer::Entities(who), Some(m.clone()));
                }
                if let Some((_, n)) = v.first_mut() {
                    *n -= 1;
                }
                v.retain(|(_, n)| *n > 0);
                let rest = Move::Say(Topic::Counters, Said::Amounts(v));
                legal(
                    Answer::Entities(who.into_iter().take(1).collect()),
                    Some(rest),
                )
            }
            (
                Decision::ChooseX { .. } | Decision::ChooseNumber { .. },
                Move::Say(Topic::Counters, Said::Amounts(v)),
            ) => {
                // (Of this one, if the question names it, or of all.)
                let prompt = match d {
                    Decision::ChooseNumber { prompt, .. } => prompt.as_str(),
                    _ => "",
                };
                let one = v.iter().position(|(r, _)| self.in_words(g, prompt, r));
                let of = |r: &Ref| {
                    self.names
                        .find(g, r)
                        .map(|e| Some(e) == source_of(d).map(Entity::Object))
                };
                let number = matches!(d, Decision::ChooseNumber { .. });
                let own = |v: &[(Ref, u32)]| {
                    let i = v.iter().position(|(r, _)| of(r) == Some(true));
                    i.filter(|_| number)
                };
                let one = one.or(own(v));
                // (Another answer is of this one.)
                let other = |e: &Entry| matches!(&e.what, What::Do(Move::Say(Topic::Counters, Said::Amounts(w))) if own(w).is_some());
                let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
                if one.is_none() && q.iter().skip(i + 1).any(other) {
                    return Fit::No;
                }
                let mut rest = v.clone();
                let n = match one {
                    Some(i) => rest.remove(i).1,
                    // (None of what isn't said.)
                    None if in_words_any(g, prompt, false) => 0,
                    // (Which of them may be the next question.)
                    None => rest.iter().map(|(_, n)| n).sum(),
                };
                let rest = Move::Say(Topic::Counters, Said::Amounts(rest));
                self.used.push((*k, What::Do(rest.clone())));
                legal(Answer::Number(n.into()), Some(rest))
            }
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
                let now = targets_now(g, *source);
                let here = format!("{KEPT}{source:?} ");
                let other = |n: &String| n.starts_with(KEPT) && !n.starts_with(&here);
                if slots.iter().all(|(n, _)| other(n)) {
                    return Fit::No;
                }
                let mut rest = slots.clone();
                // (What is a target now and is named again stays where it is, if all can.)
                let mut left = now.clone();
                let mut stays = |r: &Ref| {
                    let e = self.names.find(g, r);
                    let at = left.iter().position(|x| Some(*x) == e);
                    at.map(|i| left.swap_remove(i)).is_some()
                };
                let mut new: Vec<(usize, usize, bool)> = Vec::new();
                for (j, (_, v)) in rest.iter().enumerate() {
                    new.extend(v.iter().enumerate().map(|(i, r)| (j, i, stays(r))));
                }
                new.retain(|(j, i, _)| {
                    let e = self.names.find(g, &rest[*j].1[*i]);
                    e.is_some_and(|e| candidates.contains(&e))
                });
                let any = new.first().map(|(j, i, _)| (*j, *i));
                let mut at = new.iter().find(|(.., s)| !s).map(|(j, i, _)| (*j, *i));
                if any != at
                    && self.another_way(2, "whether a target takes another's place".into()) == 1
                {
                    at = any;
                }
                let next = at.and_then(|(j, i)| self.names.find(g, &rest[j].1.remove(i)));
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
                if counts.is_empty() && *min == 0 {
                    return legal(Answer::Entities(vec![]), None);
                }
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
            // (A vote for a card without a label.)
            (
                Decision::ChooseEntities { candidates, .. },
                Move::Say(Topic::Vote, Said::Word(w)),
            ) => {
                let named = |e: &&Entity| e.object().is_some_and(|o| g.obj(o).chars.name == *w);
                match candidates.iter().filter(named).collect::<Vec<_>>()[..] {
                    [e] => legal(Answer::Entities(vec![*e]), None),
                    _ => Fit::No,
                }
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
                let permits = match d {
                    Decision::ChooseEntities { prompt, .. } => {
                        prompt.contains("permission you're using")
                    }
                    _ => false,
                };
                let source = self.queues.get(k).and_then(|q| q.get(i)?.source.as_ref());
                let rest = matches!(source, Some(Ref::Id(_)));
                if let Decision::ChooseEntities { prompt, .. } = d {
                    let copies = prompt.to_lowercase().contains("copy");
                    let copy = |e: &Entry| matches!(e.what, What::Do(Move::Say(Topic::Copy, _)));
                    let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
                    if *t == Topic::Copy && !copies
                        || *t == Topic::Choose
                            && prompt == "Choose an object to copy"
                            && q.iter().any(copy)
                    {
                        return Fit::No;
                    }
                    // (Said of each creature that fights which one it fights.)
                    if let (Some(whom), Said::Pick(v)) = (prompt.strip_prefix(FIGHTS), said) {
                        let v = self.picked(g, v).unwrap_or_default();
                        if !v.iter().any(|e| candidates.contains(e)) {
                            return self.fights(g, k, i, whom, candidates);
                        }
                    }
                }
                let attackable = match d {
                    Decision::ChooseEntities { prompt, .. } => {
                        prompt.contains("planeswalker") || prompt.contains("battle")
                    }
                    _ => false,
                };
                match said {
                    Said::Nothing if taps && *t == Topic::ManaSource => {
                        legal(Answer::Entities(vec![]), None)
                    }
                    Said::Pick(v) if taps && *t == Topic::ManaSource => match self.picked(g, v) {
                        Err(e) => Fit::Illegal(e),
                        Ok(v) => legal(Answer::Entities(v), None),
                    },
                    Said::Split(..) | Said::Amounts(_) if pays => Fit::No,
                    // (What is left of those it's done for: not what is done with them.)
                    _ if *t == Topic::Members
                        && !attackable
                        && (rest && *min > 0 || searches(d)) =>
                    {
                        Fit::No
                    }
                    _ if matches!(
                        t,
                        Topic::Shuffle
                            | Topic::Random
                            | Topic::Other
                            | Topic::ReverseMana
                            | Topic::ManaSource
                            | Topic::MoreMana
                            | Topic::Option
                            | Topic::Symbol
                            | Topic::Zones
                            | Topic::Order
                    ) =>
                    {
                        Fit::No
                    }
                    _ if (*t == Topic::Permission) != permits => Fit::No,
                    // (What gave it may be gone.)
                    Said::Pick(v) if permits => {
                        let [r] = v.as_slice() else { return Fit::No };
                        let of = self.names.find_ever(g, r).and_then(|e| e.object());
                        let is = |e: &&Entity| {
                            let o = e.object().zip(of);
                            o.is_some_and(|(a, b)| g.current(a) == g.current(b))
                        };
                        match candidates.iter().find(is) {
                            Some(e) => legal(Answer::Entities(vec![*e]), None),
                            None => Fit::Illegal(format!("{r:?} isn't among the permissions")),
                        }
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
                        // (An answer before it may say what is chosen here.)
                        let says = |e: &Entry| {
                            let What::Do(Move::Say(_, Said::Pick(v))) = &e.what else {
                                return false;
                            };
                            let v = self.picked(g, v).unwrap_or_default();
                            !v.is_empty() && v.iter().all(|e| candidates.contains(e))
                        };
                        if q[..i].iter().any(says) {
                            return Fit::No;
                        }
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
                        let helps = matches!(d, Decision::ChooseEntities { prompt, .. }
                            if pays_with(prompt));
                        match candidates.as_slice() {
                            [one] => legal(Answer::Entities(vec![*one]), None),
                            // (With what isn't said: with all there are, or with one.)
                            all if helps => {
                                let n = all.len() + 1;
                                let what = brief(&format!("which of {all:?} pay"), 200);
                                let i = self.way(n, Loose::Payment, what);
                                let v = match i.checked_sub(1) {
                                    None => all.iter().take(*max as usize).copied().collect(),
                                    Some(i) => vec![all[i]],
                                };
                                legal(Answer::Entities(v), None)
                            }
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
                        if helps
                            && (!v.iter().all(|e| candidates.contains(e))
                                || self.another_way(2, format!("whether {v:?} helps to pay")) == 1)
                        {
                            return Fit::No;
                        }
                        let all = candidates.len() <= *min as usize;
                        if self.one_way && all && v.iter().all(|e| candidates.contains(e)) {
                            let short = v.len() < self.said_in_all(g, k, *t, candidates);
                            return match Self::forced(*t, v, candidates) {
                                Fit::Part if self.trying() && !short => {
                                    Fit::Illegal("that isn't all it takes".into())
                                }
                                f => f,
                            };
                        }
                        if *t == Topic::Choose && is_for_the_rest(g, d) {
                            return self.rest_of(g, k, i, d, v, candidates, *min);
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
            // (One question for all that is paid.)
            (
                Decision::ChooseEntities {
                    min: 0,
                    max: 2..,
                    candidates,
                    ..
                },
                Move::Pay(_, c),
            ) if c.mana.is_none() && self.pays_so_often(k, i).0.len() > 1 => {
                let (mut of, first) = self.pays_so_often(k, i);
                of.truncate(max_of(d));
                let n = of
                    .iter()
                    .filter(|(_, pays)| *pays)
                    .count()
                    .min(candidates.len());
                let what = brief(&format!("which {n} of {candidates:?} pay"), 200);
                let at = match n {
                    0 => 0,
                    _ => self.way(candidates.len() + 1 - n, Loose::Payment, what),
                };
                let last = of.last().map_or(i, |(j, _)| *j);
                self.also.extend((first..=last).filter(|j| *j != i));
                legal(Answer::Entities(candidates[at..at + n].to_vec()), None)
            }
            (Decision::ChooseEntities { min: 0, .. }, Move::Pay(false, _)) => {
                self.also.extend(self.cost_before(k, i));
                legal(Answer::Entities(vec![]), None)
            }
            (
                Decision::ChooseEntities {
                    min: 0, candidates, ..
                },
                Move::Pay(true, c),
            ) if c.mana.is_none() => {
                match self.fit(g, k, i, d, &Move::Say(Topic::May, Said::Yes)) {
                    // (Which cost, and what it's paid with where there's one thing of a kind.)
                    Fit::No if self.cost_before(k, i).is_some() => {
                        let what = brief(&format!("which of {candidates:?} pays"), 200);
                        let n = self.way(candidates.len(), Loose::Payment, what);
                        self.also.extend(self.cost_before(k, i));
                        legal(Answer::Entities(vec![candidates[n]]), None)
                    }
                    f => f,
                }
            }
            (Decision::ChooseEntities { prompt, min, .. }, Move::AttackTarget(r)) => {
                match self.picked(g, std::slice::from_ref(r)) {
                    Err(e) => Fit::Illegal(e),
                    // (What it's attacking already isn't among them.)
                    Ok(v) if prompt.starts_with(RESELECTS) && *min == 0 => {
                        let who = self.queues.get(k).and_then(|q| q.get(i)?.source.as_ref());
                        let who = who.and_then(|r| self.names.find(g, r)?.object());
                        let now = who.and_then(|id| g.combat.as_ref()?.attack_target(id));
                        match now.is_some() && v.first().copied() == now {
                            true => legal(Answer::Entities(vec![]), None),
                            false => legal(Answer::Entities(v), None),
                        }
                    }
                    Ok(v) => legal(Answer::Entities(v), None),
                }
            }
            (Decision::YesNo { prompt, .. }, m) => self.yes_no(g, k, prompt, m),
            (
                Decision::OptionalCost {
                    source,
                    repeatable,
                    name,
                    ..
                },
                Move::Say(t, said),
            ) => {
                let any = of_any_number(name);
                let n = match (t, said) {
                    // (How many it will be is said for each of them again.)
                    (Topic::X, Said::Number(n)) if any => *n,
                    (Topic::Counters, Said::Amounts(v)) if any => {
                        let n = v.iter().map(|(_, n)| i64::from(*n)).sum();
                        return legal(Answer::Number(n), Some(m.clone()));
                    }
                    (Topic::Choose | Topic::Sacrifice, Said::Pick(v)) if any => {
                        let rest = (!v.is_empty()).then(|| m.clone());
                        return legal(Answer::Number(v.len() as i64), rest);
                    }
                    (Topic::OptionalCost, Said::Number(n)) if !*repeatable && *n > 1 => {
                        let rest = Move::Say(*t, Said::Number(n - 1));
                        return legal(Answer::Bool(true), Some(rest));
                    }
                    // (Each card that could be spliced is offered in turn.)
                    (Topic::Choose, Said::Pick(v)) if name == "splice" => {
                        let is = |r: &Ref| self.names.find(g, r) == Some(Entity::Object(*source));
                        let mut rest = v.clone();
                        let i = v.iter().position(is);
                        if let Some(i) = i {
                            rest.remove(i);
                        }
                        let rest = Move::Say(*t, Said::Pick(rest));
                        let rest = (i.is_none() || v.len() > 1).then_some(rest);
                        return legal(Answer::Bool(i.is_some()), rest);
                    }
                    // ("conspire#2": of several alike. And these are always said by name.)
                    (Topic::Choose | Topic::Sacrifice, _)
                        if name.contains('#')
                            || ["kicker", "entwine", "buyback", "gift"]
                                .contains(&name.as_str()) =>
                    {
                        return Fit::No
                    }
                    (Topic::OptionalCost, Said::Number(0))
                        if name == "kicker" && !self.refusing && self.says_kicker(k, i + 1) =>
                    {
                        // (The one that can't be paid is declined there, and not offered here.)
                        match self.another_way(2, "which of its kickers this is".into()) {
                            0 => 0,
                            _ => return Fit::No,
                        }
                    }
                    (Topic::OptionalCost, Said::Number(n)) => *n,
                    // (A symbol paid with life.)
                    (Topic::Symbol, Said::Word(w)) if name.contains(" life (") => {
                        i64::from(w == "PaysLife")
                    }
                    (Topic::OptionalCost | Topic::May, Said::Yes) => 1,
                    (Topic::OptionalCost | Topic::May, Said::No) => 0,
                    (Topic::OptionalCost | Topic::Choose | Topic::Sacrifice, Said::Nothing) => 0,
                    (Topic::Choose | Topic::Sacrifice, Said::Pick(v)) => {
                        // (What it's paid with is the answer to the next question, if this one
                        // doesn't name it.)
                        let named = v.iter().all(|r| self.in_words(g, name, r));
                        let rest = (!named).then(|| m.clone());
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
            // (How many, then which.)
            (
                Decision::ChooseX { source, .. },
                Move::Say(Topic::Choose | Topic::Sacrifice | Topic::Discard, Said::Pick(v)),
            ) if !self.refusing && costs_any_number(g, *source) => {
                legal(Answer::Number(v.len() as i64), Some(m.clone()))
            }
            // (How much is paid, and that it is: one question here, or two.)
            (Decision::ChooseX { .. }, Move::Say(Topic::Number, Said::Number(n)))
                if self.paid_with_next(k, i).is_some() && !self.refusing =>
            {
                let what = "whether the number is of what is paid".to_string();
                if let Some(v) = self
                    .paid_with_next(k, i)
                    .filter(|_| self.another_way(2, what) == 1)
                {
                    self.pay_from(g, k, &v);
                    self.also.push(i + 1);
                }
                legal(Answer::Number(*n), None)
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
            // ("A color or colors": how many, and then which, one after another there.)
            (
                Decision::ChooseOption {
                    prompt, options, ..
                },
                Move::Say(Topic::Number, Said::Number(n)),
            ) if prompt == "Choose a color or colors" => self.colors(k, i, options, *n),
            // (How a hybrid symbol is paid is no mode.)
            (Decision::ChooseOption { prompt, .. }, Move::Say(Topic::Modes, _))
                if prompt.starts_with("How will you pay") =>
            {
                Fit::No
            }
            // (Those with one possible answer are only asked for here.)
            (
                Decision::ChooseOption {
                    prompt, options, ..
                },
                Move::Say(Topic::Symbol, Said::Word(_)),
            ) if prompt.starts_with("How will you pay {") && !self.refusing => {
                match self.option(g, d, options, m) {
                    Fit::Illegal(_) => Fit::No,
                    f => match self.another_way(2, format!("whether {m:?} is of {prompt}")) {
                        0 => f,
                        _ => Fit::No,
                    },
                }
            }
            (Decision::ChooseOption { options, .. }, m) => self.option(g, d, options, m),
            (
                Decision::Divide { recipients, .. },
                Move::Say(Topic::Divide | Topic::Counters, Said::Amounts(v)),
            ) => match self.amounts(g, v, recipients) {
                Ok(v) => legal(Answer::Numbers(v), None),
                Err(e) => Fit::Illegal(e),
            },
            (
                Decision::Divide {
                    total, recipients, ..
                },
                Move::Say(Topic::Number, Said::Number(_)),
            ) => {
                // (Asked of each in turn, but for the last: what is left.)
                let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
                let said = q.iter().skip(i).map_while(|e| match &e.what {
                    What::Do(Move::Say(Topic::Number, Said::Number(n))) => Some(*n),
                    _ => None,
                });
                let said: Vec<i64> = said.take(recipients.len()).collect();
                let turns = ways::turns(recipients.len());
                let what = brief(&format!("{said:?} for {d:?}"), 300);
                let at = self.way(turns.len(), Loose::Listed, what);
                let order = &turns[at];
                let mut v = vec![0i64; recipients.len()];
                for (n, to) in said.iter().zip(order) {
                    v[*to] = *n;
                }
                if said.len() < order.len() {
                    v[order[order.len() - 1]] += i64::from(*total) - said.iter().sum::<i64>();
                }
                let f = legal(Answer::Numbers(v), None);
                if matches!(f, Fit::Yes(..)) {
                    self.also.extend(i + 1..i + said.len());
                }
                f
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
                // (What isn't named stays on top, below what is.)
                let named: Vec<ObjectId> = away.iter().chain(&on_top).copied().collect();
                on_top.extend(cards.iter().filter(|c| !named.contains(c)));
                let mut all: Vec<ObjectId> = away.iter().chain(&on_top).copied().collect();
                let mut want = cards.clone();
                all.sort_unstable();
                want.sort_unstable();
                match all == want {
                    true => {
                        if !self.refusing {
                            let down: Vec<ObjectId> = away.iter().rev().copied().collect();
                            self.names.renewed(g, &down);
                        }
                        Fit::Yes(Answer::Split(on_top, away), None)
                    }
                    false => Fit::Illegal(format!("{m:?} isn't of the cards looked at")),
                }
            }
            // (Which to cast next, one after another there.)
            (Decision::Order { prompt, items }, Move::Say(Topic::Choose, Said::Pick(v)))
                if CASTS.iter().any(|p| prompt.starts_with(p)) && !v.is_empty() =>
            {
                self.casts_in_turn(g, k, i, items)
            }
            // (Each copy more is put among the others: how many of them come before it.)
            (Decision::Order { prompt, items }, Move::Say(Topic::Number, Said::Number(_)))
                if prompt.starts_with("Order the copies ") =>
            {
                self.copies_placed(k, i, items.len())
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

    /// All there are, which must be chosen: the scenario may say them one after the other, and
    /// not the last.
    fn forced(t: Topic, v: Vec<Entity>, candidates: &[Entity]) -> Fit {
        if v.is_empty() && !candidates.is_empty() {
            return match t {
                // (Another search, that found nothing.)
                Topic::Search => Fit::No,
                _ => Fit::Illegal("none of them isn't an answer".into()),
            };
        }
        match v.len() == candidates.len() {
            true => Fit::Yes(Answer::Entities(v), None),
            // (Or it's which of them, for the question after this one.)
            false => Fit::Part,
        }
    }

    /// How many of these the player's answers up to their next action name.
    fn said_in_all(&self, g: &Game, k: &Key, t: Topic, of: &[Entity]) -> usize {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let now = q.iter().take_while(|e| !takes_priority(&e.what));
        let mut all: Vec<Entity> = now
            .filter_map(|e| match &e.what {
                What::Do(Move::Say(u, Said::Pick(v))) if *u == t => self.picked(g, v).ok(),
                _ => None,
            })
            .flatten()
            .filter(|e| of.contains(e))
            .collect();
        all.sort();
        all.dedup();
        all.len()
    }

    /// The answer which of the costs is paid, right before the one whether it is.
    fn cost_before(&self, k: &Key, i: usize) -> Option<usize> {
        let j = i.checked_sub(1)?;
        let e = self.queues.get(k)?.get(j)?;
        matches!(e.what, What::Do(Move::Say(Topic::Cost, _))).then_some(j)
    }

    /// What the player pays with, if that they do is their next answer after this one.
    fn paid_with_next(&self, k: &Key, i: usize) -> Option<Vec<Ref>> {
        match &self.queues.get(k)?.get(i + 1)?.what {
            What::Do(Move::Pay(true, c)) => c.mana.clone(),
            _ => None,
        }
    }

    /// The order of copies of which the last ones are put among the others, each after so many
    /// of them as a number says.
    fn copies_placed(&mut self, k: &Key, i: usize, n: usize) -> Fit {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let now = q.iter().enumerate().skip(i);
        let now = now.take_while(|(_, e)| !takes_priority(&e.what));
        let ahead: Vec<(usize, usize)> = now
            .filter_map(|(j, e)| match &e.what {
                What::Do(Move::Say(Topic::Number, Said::Number(n))) => Some((j, *n as usize)),
                _ => None,
            })
            .collect();
        let Some(first) = n.checked_sub(ahead.len()).filter(|f| *f > 0) else {
            return Fit::No;
        };
        let mut order: Vec<usize> = (0..first).collect();
        for (j, at) in &ahead {
            if *at > order.len() {
                return Fit::No;
            }
            order.insert(*at, order.len());
            self.also.extend(Some(*j).filter(|j| *j != i));
        }
        Fit::Yes(Answer::Indices(order), None)
    }

    /// The option that is these colors, which the next `n` answers name.
    fn colors(&mut self, k: &Key, i: usize, options: &[String], n: i64) -> Fit {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let now = q.iter().enumerate().skip(i + 1);
        let now = now.take_while(|(_, e)| !takes_priority(&e.what));
        let named = now.filter_map(|(j, e)| match &e.what {
            What::Do(Move::Say(_, Said::Word(w))) => Some((j, w.to_lowercase())),
            _ => None,
        });
        let named: Vec<(usize, String)> = named.take(n.max(0) as usize).collect();
        let mut want: Vec<&str> = named.iter().map(|(_, w)| w.as_str()).collect();
        want.sort_unstable();
        let is = |o: &String| {
            let mut v: Vec<&str> = o.split(" and ").collect();
            v.sort_unstable();
            v == want
        };
        match options.iter().position(is) {
            Some(at) => {
                self.also.extend(named.iter().map(|(j, _)| *j));
                Fit::Yes(Answer::Index(at), None)
            }
            None => Fit::No,
        }
    }

    /// In which order the player casts these, by which they name one after another; the last may
    /// not be named.
    fn casts_in_turn(&mut self, g: &Game, k: &Key, i: usize, items: &[String]) -> Fit {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let now = q.iter().enumerate().skip(i);
        let now = now.take_while(|(_, e)| !takes_priority(&e.what));
        let mut order: Vec<usize> = Vec::new();
        let mut used = Vec::new();
        for (j, e) in now {
            let What::Do(Move::Say(Topic::Choose, Said::Pick(v))) = &e.what else {
                continue;
            };
            let [r] = v.as_slice() else { break };
            // (It may have been exiled face down.)
            let name = self.names.find(g, r).and_then(|e| e.object()).map(|o| {
                let own = g.obj(o).chars.name.to_string();
                let card = g.obj(o).card.as_ref().map(|c| c.name.to_string());
                card.filter(|_| own.is_empty()).unwrap_or(own)
            });
            let is = |n: &usize| !order.contains(n) && name.as_ref() == Some(&items[*n]);
            let Some(n) = (0..items.len()).find(is) else {
                break;
            };
            order.push(n);
            used.push(j);
        }
        if order.is_empty() {
            return Fit::No;
        }
        let rest = (0..items.len()).filter(|n| !order.contains(n));
        let rest: Vec<usize> = rest.collect();
        order.extend(rest);
        self.also.extend(used.into_iter().filter(|j| *j != i));
        Fit::Yes(Answer::Indices(order), None)
    }

    /// Whether an answer after this one names some of these, before the player acts again.
    fn named_later(&self, g: &Game, k: &Key, i: usize, of: &[Entity]) -> bool {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let mut now = q
            .iter()
            .skip(i + 1)
            .take_while(|e| !takes_priority(&e.what));
        now.any(|e| match &e.what {
            What::Do(Move::Say(
                Topic::Sacrifice | Topic::Discard | Topic::Choose,
                Said::Pick(v),
            )) => {
                let v = self.picked(g, v).unwrap_or_default();
                !v.is_empty() && v.iter().all(|e| of.contains(e))
            }
            _ => false,
        })
    }

    /// Where the player's next answers say one after the other whether they pay, whether they
    /// do, and where the first of those is, with the cost it is said of.
    fn pays_so_often(&self, k: &Key, i: usize) -> (Vec<(usize, bool)>, usize) {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let of = |(j, e): (usize, &Entry)| match &e.what {
            What::Do(Move::Pay(b, _)) => Some(Some((j, *b))),
            What::Do(Move::Say(Topic::Cost, _)) => Some(None),
            _ => None,
        };
        let all = q.iter().enumerate().skip(i).map_while(of).flatten();
        (all.collect(), self.cost_before(k, i).unwrap_or(i))
    }

    /// An offer to pay one of several costs, each offered in turn here ("Pay {1}? If you don't,
    /// destroy it unless you pay 1 life"): in the order they're printed, or the other way round.
    #[allow(clippy::too_many_arguments)]
    fn one_of_costs(
        &mut self,
        g: &Game,
        k: &Key,
        i: usize,
        d: &Decision,
        prompt: &str,
        theirs: &str,
        n: usize,
    ) -> Fit {
        let (_, other) = prompt.split_once("If you don't, ").unwrap_or_default();
        let more = other.starts_with("you may pay ") || other.contains("unless you ");
        // (Which cost it is may be the next question.)
        if !more && !prompt.starts_with("Pay ") {
            return Fit::No;
        }
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let pay = q
            .iter()
            .enumerate()
            .skip(i + 1)
            .find_map(|(j, e)| match &e.what {
                What::Do(m @ Move::Pay(b, _)) => Some((j, *b, m.clone())),
                _ => None,
            });
        let Some((j, pays, m)) = pay else {
            return Fit::No;
        };
        let what = brief(&format!("{theirs} [{n}]: {d:?}"), 300);
        let rest = |n: usize| Some(Move::Say(Topic::Cost, Said::Places(theirs.into(), vec![n])));
        if !pays {
            if !more {
                self.also.push(j);
            }
            self.loose.push((Loose::Payment, what));
            return Fit::Yes(Answer::Bool(false), rest(n).filter(|_| more));
        }
        let mut now = n == 0 || !more;
        match more {
            true => {
                if self.way(2, Loose::Payment, what) == 1 {
                    now = !now;
                }
            }
            false => self.loose.push((Loose::Payment, what)),
        }
        if !now {
            return Fit::Yes(Answer::Bool(false), rest(n.saturating_sub(1)));
        }
        match self.fit(g, k, j, d, &m) {
            Fit::Yes(a, None) => {
                self.also.push(j);
                Fit::Yes(a, None)
            }
            f => f,
        }
    }

    /// Which clause is chosen, by its place among all clauses of theirs: some of these may come
    /// before what there is a choice of.
    fn clause(&mut self, k: &Key, i: usize, options: &[String], v: &[usize], d: &Decision) -> Fit {
        let [n] = v else { return Fit::No };
        let what = brief(&format!("ChooseClause {v:?}: {d:?}"), 300);
        // (Said for each of several in an order that isn't asked for here: for which of them is
        // this one?)
        if !self.refusing && self.reordered(k) {
            let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
            let one = |e: &Entry| match &e.what {
                What::Do(Move::Say(Topic::Option, Said::Places(p, v))) if p == "ChooseClause" => {
                    v.first().copied()
                }
                _ => None,
            };
            let run: Vec<usize> = q.iter().skip(i).map_while(one).collect();
            let first = q[i].what.clone();
            let j = self.way(run.len(), Loose::Order, what.clone());
            if let (Some(n), What::Do(m), true) = (run.get(j), first, j > 0) {
                if *n >= options.len() {
                    return Fit::No;
                }
                self.also.push(i + j);
                return Fit::Yes(Answer::Index(*n), Some(m));
            }
        }
        if let Some((i, j)) = ways::within("ChooseClause", v, d).filter(|_| !self.refusing) {
            self.loose.push((Loose::Listed, what));
            let rest = Move::Say(Topic::Option, Said::Places("ChooseClause".into(), vec![j]));
            return Fit::Yes(Answer::Index(i), Some(rest));
        }
        let all = options.len();
        let known = self.clauses.iter().find(|(o, _)| o == options).map(|x| x.1);
        let known = known.filter(|before| self.refusing || (*before..before + all).contains(n));
        let before = match known {
            Some(b) => b,
            None => {
                // (By the one that is chosen, if this is another one that isn't to be.)
                let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
                let chosen = q.iter().skip(i).find_map(|e| match &e.what {
                    What::Do(Move::Say(Topic::Option, Said::Places(p, v)))
                        if p == "ChooseClause" =>
                    {
                        v.first()
                    }
                    _ => None,
                });
                let Some(chosen) = chosen else { return Fit::No };
                let least = (chosen + 1).saturating_sub(all);
                let b = least + self.way(chosen + 1 - least, Loose::Listed, what);
                self.clauses.retain(|(o, _)| o != options);
                self.clauses.push((options.to_vec(), b));
                b
            }
        };
        match n.checked_sub(before).filter(|i| *i < all) {
            Some(i) => Fit::Yes(Answer::Index(i), None),
            None => Fit::Illegal(format!("clause {n} isn't among {options:?}")),
        }
    }

    /// Whether an order of the things an effect goes over is said in this step that isn't theirs
    /// and that nothing has asked for.
    fn reordered(&self, k: &Key) -> bool {
        let step = self.queues.range((k.0, k.1, 0)..=(k.0, k.1, usize::MAX));
        step.flat_map(|(_, q)| q).any(|e| match &e.what {
            What::Do(Move::Say(Topic::Order, Said::Places(p, v))) => {
                p == "OrderForEach" && !v.windows(2).all(|w| w[0] < w[1])
            }
            _ => false,
        })
    }

    /// The room of a dungeon with that number, of those that may be next.
    fn room(&self, g: &Game, seat: usize, options: &[String], n: usize) -> Fit {
        let here = mtg_engine::dungeons::marker(g, PlayerId(seat as u8));
        let next = here.and_then(|(d, room)| {
            let mut all = mtg_engine::dungeons::rooms(g.obj(d)).into_iter();
            all.find(|(r, _)| *r == room).map(|(_, to)| to)
        });
        match next.filter(|v| v.len() == options.len()) {
            None => Fit::No,
            Some(v) => match v.iter().position(|r| *r == n) {
                Some(i) => Fit::Yes(Answer::Index(i), None),
                None => Fit::Illegal(format!("room {n} isn't among {options:?}")),
            },
        }
    }

    /// The dungeon with a number of theirs: the same one each time.
    fn dungeon(&mut self, options: &[String], n: usize, what: String) -> Fit {
        let known = self.dungeon_of.get(&n);
        if let Some(i) = known.and_then(|d| options.iter().position(|o| o == d)) {
            return Fit::Yes(Answer::Index(i), None);
        }
        let other = |o: &String| self.dungeon_of.values().any(|d| d == o);
        let free: Vec<usize> = (0..options.len())
            .filter(|i| !other(&options[*i]))
            .collect();
        if free.is_empty() {
            return Fit::No;
        }
        let i = free[self.way(free.len(), Loose::Listed, what)];
        self.dungeon_of.insert(n, options[i].clone());
        Fit::Yes(Answer::Index(i), None)
    }

    /// Which of an effect's creatures fights this one: the scenario says for each in turn, but
    /// for the last, which one it fights.
    fn fights(&mut self, g: &Game, k: &Key, i: usize, whom: &str, candidates: &[Entity]) -> Fit {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let said = q.iter().skip(i).map_while(|e| match &e.what {
            What::Do(Move::Say(Topic::Choose, Said::Pick(v))) => v.first().cloned(),
            _ => None,
        });
        let said: Vec<Ref> = said.take(candidates.len()).collect();
        if said.is_empty() {
            return Fit::No;
        }
        let at = said.iter().position(|r| self.in_words(g, whom, r));
        let Some(one) = candidates.get(at.unwrap_or(said.len())) else {
            return Fit::No;
        };
        let a = Answer::Entities(vec![*one]);
        match at {
            // (That entry is done with, and this one stays.)
            Some(j) if j > 0 => {
                self.also.push(i + j);
                let first = q[i].what.clone();
                match first {
                    What::Do(m) => Fit::Yes(a, Some(m)),
                    _ => Fit::No,
                }
            }
            Some(_) => Fit::Yes(a, None),
            None => match &q[i].what {
                What::Do(m) => Fit::Yes(a, Some(m.clone())),
                _ => Fit::No,
            },
        }
    }

    /// Whether what is refused is of a question asked of one object after another here: it's
    /// noted then as what must not be among them.
    fn one_after_another(&mut self, g: &Game, d: &Decision, m: &Move) -> bool {
        if matches!(d, Decision::ChooseEntities { .. }) {
            return false;
        }
        let refs: Vec<Ref> = match m {
            Move::Say(Topic::Members, Said::Pick(v)) => v.clone(),
            Move::Say(Topic::Time | Topic::Counters, Said::Amounts(v)) => {
                v.iter().map(|(r, _)| r.clone()).collect()
            }
            _ => return false,
        };
        let Ok(v) = self.picked(g, &refs) else {
            return false;
        };
        if v.is_empty() {
            return false;
        }
        self.barred.push((v, brief(&format!("{m:?}"), 200)));
        true
    }

    /// Whether the X said for a spell is that of its mana cost, not how often another cost of it
    /// is paid.
    fn other_x(&self, g: &Game, d: &Decision) -> bool {
        let cost = source_of(d).and_then(|s| g.obj(s).chars.mana_cost.as_ref());
        cost.is_some_and(|c| c.to_string().contains("{X}"))
    }

    /// Whether the player's next answers say again what an ability makes.
    fn says_yield(&self, g: &Game) -> bool {
        let q = self.queues.get(&key(g, self.asked));
        let q = q.map(Vec::as_slice).unwrap_or(&[]);
        let mut now = q.iter().take_while(|e| !takes_priority(&e.what));
        now.any(|e| matches!(&e.what, What::Do(Move::Say(_, Said::Places(p, _))) if p == "ChooseManaYield"))
    }

    /// Whether an answer that says whether something is paid comes after this one, before their
    /// next action.
    fn pays_next(&self, k: &Key, i: usize) -> bool {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let mut next = q
            .iter()
            .skip(i + 1)
            .take_while(|e| !takes_priority(&e.what));
        next.any(|e| matches!(e.what, What::Do(Move::Pay(..))))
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
        if casts_many(d) && !self.refusing && t == Topic::Choose && v.len() == 1 {
            return self.all_cast(g, k, i, d, v, candidates);
        }
        let within = v.iter().filter(|e| candidates.contains(e)).count();
        // (What is found in one place after the other, or of one kind after the other, is one
        // answer there.)
        let found = t == Topic::Search && !self.refusing;
        if found && within == 0 && min == 0 && !v.is_empty() {
            let what = format!("whether {v:?} is what another search finds");
            if self.another_way(2, what) == 1 {
                let after = v.iter().map(Names::id).collect();
                let rest = Some(Move::Say(t, Said::Pick(after)));
                return Fit::Yes(Answer::Entities(vec![]), rest);
            }
        }
        if within < v.len()
            && within >= (min as usize).max(1)
            && (v.len() > max as usize || found)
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
        let mut may = Vec::new();
        while !self.refusing && rest.is_none() && v.len() + more.0.len() < max as usize {
            let next = self.queues.get(k).and_then(|q| q.get(later));
            match next.map(|e| &e.what) {
                // (Whether to choose another one is an answer of its own there.)
                Some(What::Do(Move::Say(Topic::May, Said::Yes))) => may.push(later),
                Some(What::Do(Move::Say(Topic::May, Said::No)))
                    if !may.is_empty() || !more.1.is_empty() =>
                {
                    more.1.push(later);
                    break;
                }
                Some(What::Do(Move::Say(u, Said::Pick(w)))) if *u == t => {
                    let w = self.picked(g, w).unwrap_or_default();
                    let new = |e: &Entity| {
                        candidates.contains(e) && !v.contains(e) && !more.0.contains(e)
                    };
                    if !w.iter().all(new) {
                        break;
                    }
                    more.1.append(&mut may);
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
        if !more.0.is_empty() && self.another_way(2, format!("all of {:?} at once", more.0)) == 1 {
            v.extend(more.0);
            used.extend(more.1);
        }
        // (Each yes after that is to one more thing, of which there was only one to choose.)
        if !may.is_empty() && v.len() + may.len() <= max as usize {
            let new: Vec<Entity> = candidates
                .iter()
                .filter(|e| !v.contains(e))
                .copied()
                .collect();
            let all = match new.len() <= MOST_SUBSETS {
                true => subsets(&new, may.len()),
                false => vec![],
            };
            if !all.is_empty() && all.len() < MOST_SUBSETS {
                let what = format!("which {} more are chosen", may.len());
                if let Some(n) = self.another_way(all.len() + 1, what).checked_sub(1) {
                    v.extend(&all[n]);
                    used.extend(may);
                }
            }
        }
        if let Decision::ChooseEntities { prompt, .. } = d {
            if pays_with(prompt) && !v.is_empty() && !self.refusing && self.also.is_empty() {
                self.pays_too(g, prompt, candidates, max, &mut v);
            }
        }
        let a = Answer::Entities(v);
        if let Some(e) = unfit(g, d, &a) {
            return Fit::Illegal(format!("{e}: {}", brief(&format!("{a:?} for {d:?}"), 400)));
        }
        self.also.extend(used);
        Fit::Yes(a, rest)
    }

    /// All the spells that the answers up to the player's next action say are cast.
    fn all_cast(
        &mut self,
        g: &Game,
        k: &Key,
        i: usize,
        d: &Decision,
        mut v: Vec<Entity>,
        candidates: &[Entity],
    ) -> Fit {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let now = q.iter().take_while(|e| !takes_priority(&e.what));
        let name = |e: &Entity| e.object().map(|o| g.obj(o).chars.name.clone());
        let (mut used, mut offers) = (Vec::new(), 0);
        for (j, e) in now.enumerate().filter(|(j, _)| *j != i) {
            match &e.what {
                What::Do(Move::Say(Topic::May, Said::Yes)) => {
                    offers += 1;
                    used.push(j);
                }
                What::Do(Move::Say(Topic::May, Said::No)) => used.push(j),
                What::Do(Move::Say(Topic::Choose, Said::Pick(w))) if w.len() == 1 => {
                    // (Once one of them is cast, its number is the next one's of that name.)
                    let said = self.names.find(g, &w[0]);
                    let alike = |x: &&Entity| said.is_some_and(|e| name(&e) == name(x));
                    let new = |x: &&Entity| !v.contains(x);
                    let of = said.filter(|e| candidates.contains(e) && new(&e));
                    let of = of.or(candidates.iter().filter(new).find(alike).copied());
                    if let Some(e) = of {
                        v.push(e);
                        used.push(j);
                    }
                }
                _ => {}
            }
        }
        // (Which one it is isn't asked of the last.)
        let left: Vec<Entity> = candidates
            .iter()
            .filter(|x| !v.contains(x))
            .copied()
            .collect();
        if !left.is_empty() && v.len() + left.len() == offers {
            v.extend(left);
        }
        let a = Answer::Entities(v);
        if let Some(e) = unfit(g, d, &a) {
            return Fit::Illegal(format!("{e}: {}", brief(&format!("{a:?} for {d:?}"), 400)));
        }
        self.also.extend(used);
        Fit::Yes(a, None)
    }

    /// All but those that are kept, which an answer and the ones after it say.
    #[allow(clippy::too_many_arguments)]
    fn rest_of(
        &mut self,
        g: &Game,
        k: &Key,
        i: usize,
        d: &Decision,
        v: Vec<Entity>,
        all: &[Entity],
        min: u32,
    ) -> Fit {
        let mut kept = d.clone();
        let n = all.len() as u32 - min;
        if let Decision::ChooseEntities { min, max, .. } = &mut kept {
            (*min, *max) = (n, n);
        }
        match self.pick(g, k, i, &kept, Topic::Choose, v, all, n, n) {
            Fit::Yes(Answer::Entities(v), rest) => {
                let others = all.iter().filter(|e| !v.contains(e));
                Fit::Yes(Answer::Entities(others.copied().collect()), rest)
            }
            f => f,
        }
    }

    fn yes_no(&mut self, g: &Game, k: &Key, prompt: &str, m: &Move) -> Fit {
        let yes = |b: bool| Fit::Yes(Answer::Bool(b), None);
        match m {
            Move::Targets(_) if retargets(prompt) => Fit::Yes(Answer::Bool(true), Some(m.clone())),
            // (There that isn't asked if there is no other target: it's about what comes next.)
            Move::Say(Topic::May, Said::Yes) if retargets(prompt) => {
                match self.another_way(2, format!("whether the yes is to {prompt:?}")) {
                    0 => yes(true),
                    _ => Fit::No,
                }
            }
            Move::Pay(true, c) if self.refusing && !self.could_pay(g, k, prompt, c) => {
                Fit::Illegal(format!("{prompt} can't be paid from {:?}", c.mana))
            }
            Move::Pay(b, c) => {
                if let Some(v) = c.mana.as_ref().filter(|_| *b) {
                    self.pay_from(g, k, v);
                }
                yes(*b)
            }
            // (What they do is the answer.)
            Move::AttackTarget(_) | Move::Targets(_)
                if prompt.starts_with("Do what you may do?") =>
            {
                Fit::Yes(Answer::Bool(true), Some(m.clone()))
            }
            // (Paid from the sources said, which stay said until they're used.)
            Move::Say(Topic::ManaSource | Topic::MoreMana, said)
                if prompt.starts_with("Activate mana abilities") || prompt.starts_with("Pay {") =>
            {
                let rest = (*said != Said::Nothing).then(|| m.clone());
                Fit::Yes(Answer::Bool(true), rest)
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
            Move::Say(Topic::Number, Said::Number(n @ (0 | 1)))
                if prompt.starts_with("You may draw a card") =>
            {
                yes(*n == 1)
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
                // (Not another offer that comes while a library is searched.)
                (Topic::Search, _) if prompt.starts_with("Cast ") => Fit::No,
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
                    // (It may be the answer for the first of several: none from this graveyard.)
                    true if !self.refusing && self.picks_more(k, *t) => {
                        let what = "whether none is chosen at all".to_string();
                        match self.another_way(2, what) {
                            0 => yes(false),
                            _ => Fit::Yes(Answer::Bool(true), Some(m.clone())),
                        }
                    }
                    true => yes(false),
                    false if v.iter().all(|r| self.in_words(g, prompt, r)) => yes(true),
                    // (What is chosen is the next answer.)
                    false => Fit::Yes(Answer::Bool(true), Some(m.clone())),
                },
                (Topic::Copy, Said::Word(_)) => Fit::No,
                (Topic::Word | Topic::Symbol, Said::Word(w)) => {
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

    /// Whether the player's next answers to such a question choose something after one that
    /// chooses nothing.
    fn picks_more(&self, k: &Key, t: Topic) -> bool {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let now = q.iter().take_while(|e| !takes_priority(&e.what));
        let mut picks = now.filter_map(|e| match &e.what {
            What::Do(Move::Say(x, Said::Pick(v))) if *x == t => Some(v.is_empty()),
            _ => None,
        });
        picks.next() == Some(true) && picks.any(|none| !none)
    }

    /// Whether a cost asked for ("Pay {3}?") can be paid with what the player has and the
    /// sources said.
    fn could_pay(&self, g: &Game, k: &Key, prompt: &str, c: &Choices) -> bool {
        let Some(v) = &c.mana else {
            return true;
        };
        let cost = prompt.find('{').map(|i| &prompt[i..]);
        let end = |s: &&str| s.find(|c: char| !"{}/".contains(c) && !c.is_alphanumeric());
        let cost = cost.map(|s| &s[..end(&s).unwrap_or(s.len())]);
        let Some((cost, _)) = cost.and_then(mtg_engine::oracle::costs::parse_cost) else {
            return true;
        };
        let mut ids: Vec<ObjectId> = Vec::new();
        for r in v {
            ids.extend(self.source_of_mana(g, r, &ids));
        }
        let p = PlayerId(k.2 as u8);
        let mut copy = g.clone();
        let from = [(p, ids)].into_iter().collect();
        copy.special.mana_from = Some(Arc::new(Mutex::new(from)));
        let ctx = mtg_engine::eval::Ctx::new(None, p);
        copy.can_pay_cost(p, &cost, None, &ctx)
    }

    /// The player pays from these sources and no others.
    pub fn pay_from(&mut self, g: &Game, k: &Key, said: &[Ref]) {
        let mut ids: Vec<ObjectId> = Vec::new();
        for r in said {
            match self.source_of_mana(g, r, &ids) {
                Some(o) => ids.push(o),
                None if self.trying() => {
                    self.impossible
                        .get_or_insert(format!("no source of mana {r:?}"));
                }
                None => self.fail(g, format!("no source of mana {r:?}")),
            }
        }
        let p = PlayerId(k.2 as u8);
        self.sources.extend(ids.iter().map(|id| (p, *id)));
        self.sourced.extend(&ids);
        if self.asks_greatest(k) {
            self.held.extend(ids.iter().map(|id| (p, *id)));
            return;
        }
        let mut m = lock(&self.mana);
        m.entry(p).or_default().extend(ids);
    }

    /// Whether the greatest number a player may choose is compared before their next action.
    fn asks_greatest(&self, k: &Key) -> bool {
        let q = self.queues.get(k).map(Vec::as_slice).unwrap_or(&[]);
        let mut now = q.iter().take_while(|e| !takes_priority(&e.what));
        now.any(|e| {
            let What::Check(Fact::Question(a)) = &e.what else {
                return false;
            };
            matches!(a, Asked::Number { most: Some(_), .. })
        })
    }

    /// The source a payment uses after those: what is named again is the next of that name, as
    /// the one before it may be gone by then (a Treasure).
    fn source_of_mana(&self, g: &Game, r: &Ref, before: &[ObjectId]) -> Option<ObjectId> {
        let id = self.names.find(g, r)?.object()?;
        let Ref::Named(n, i) = r else {
            return Some(id);
        };
        if !before.contains(&id) {
            return Some(id);
        }
        let all = (*i..).map_while(|i| self.names.find(g, &Ref::Named(n.clone(), i))?.object());
        let mut all = all.filter(|o| !before.contains(o));
        all.next().or(Some(id))
    }

    /// Where a player's next answers say the sources for a payment, up to "no more". (What
    /// their mana abilities cost and make is said between them.) If more sources come after that,
    /// it may have been said of the payment for one of those abilities.
    fn payment(&mut self, k: &Key) -> Option<std::ops::Range<usize>> {
        let q = self.queues.get(k)?;
        // (Each land's mana ability is activated, those that others pay for among them.)
        let all = |e: &Entry| matches!(&e.what, What::Do(Move::Say(_, Said::Places(p, _))) if p == "OrderManaActivations");
        if q.iter().any(all) {
            return None;
        }
        let start = q.iter().position(|e| says_source(&e.what))?;
        let first = |e: &Entry| takes_priority(&e.what) || matches!(e.what, What::Check(_));
        if q[..start].iter().any(first) {
            return None;
        }
        let all = q[start..].iter().map(|e| &e.what);
        let all = all.take_while(|w| says_source(w) || of_source(w));
        let places = all.enumerate().filter(|(_, w)| says_source(w));
        let places: Vec<(usize, bool)> = places.map(|(i, w)| (i, ends_payment(w))).collect();
        let last = places.last().map_or(0, |(i, _)| i + 1);
        let first = places.iter().find(|(_, ends)| *ends);
        let first = first.map_or(last, |(i, _)| i + 1);
        let more = places.iter().any(|(i, ends)| *i >= first && !ends);
        let whole = more && {
            let one = self.nested;
            let one = one.unwrap_or_else(|| {
                self.another_way(2, "whether the sources are for one payment".into()) == 1
            });
            self.nested = Some(one);
            one
        };
        Some(start..start + if whole { last } else { first })
    }

    /// A source an answer said has been used: the answer is done with, and "no more" after it.
    fn said(&mut self, g: &Game, l: &Lent) {
        self.lent.retain(|x| x.seat != l.seat || x.id != l.id);
        self.paid.push(l.id);
        let Some(q) = self.queues.get_mut(&key(g, l.seat)) else {
            return;
        };
        let is = |e: &Entry| {
            says_source(&e.what)
                && matches!(&e.what, What::Do(Move::Say(_, Said::Pick(v))) if *v == [l.of.clone()])
        };
        let Some(i) = q.iter().position(is) else {
            return;
        };
        q.remove(i);
        let next = q.iter().skip(i).position(|e| !of_source(&e.what));
        if let Some(j) = next.map(|n| n + i).filter(|j| ends_payment(&q[*j].what)) {
            q.remove(j);
        }
    }

    /// A payment that was to use no sources (any more) is over, and so is what an effect did for
    /// each of several.
    pub fn no_more(&mut self, g: &Game) {
        for seat in 0..self.names.players.len() {
            if let Some(q) = self.queues.get_mut(&key(g, seat)) {
                let n = q.iter().take_while(|e| ends_payment(&e.what)).count();
                q.drain(..n);
                let rest = |e: &Entry| {
                    matches!(e.source, Some(Ref::Id(_)))
                        && matches!(&e.what, What::Do(Move::Say(_, s))
                            if matches!(s, Said::Pick(v) if v.is_empty())
                                || matches!(s, Said::Amounts(v) if v.is_empty()))
                };
                q.retain(|e| !rest(e));
            }
        }
    }

    /// A payment that is no action of a player's own (a cost that an effect asks for, a tax on
    /// an attack, a spell cast as something resolves) is made from the sources the player's
    /// next answers say, and no others. What has made mana since is said and done.
    pub fn lend(&mut self, g: &Game) {
        let made = |l: &&Lent| made_mana(g, l.since).contains(&l.id);
        let used: Vec<Lent> = self.lent.iter().filter(made).cloned().collect();
        for l in &used {
            self.said(g, l);
        }
        let since = self.seen.1 * usize::from(self.seen.0 == g.turn.number);
        for seat in 0..self.names.players.len() {
            let p = PlayerId(seat as u8);
            let own = |d: &Doing| d.player == seat && d.pays;
            let mut mine = self.sources.iter().filter(|(x, _)| *x == p).peekable();
            // (The sources said with something come first.)
            let waits = mine.peek().is_some() && {
                let made = made_mana(g, since);
                mine.any(|(_, id)| !made.contains(id))
            };
            if waits || self.doing.as_ref().is_some_and(own) {
                continue;
            }
            let k = key(g, seat);
            if self.asks_greatest(&k) {
                lock(&self.mana).remove(&p);
                continue;
            }
            let Some(r) = self.payment(&k) else {
                if self.lent.iter().any(|l| l.seat == seat) {
                    self.lent.retain(|l| l.seat != seat);
                    lock(&self.mana).remove(&p);
                }
                continue;
            };
            let said = self.queues[&k][r].iter().filter_map(|e| match &e.what {
                What::Do(Move::Say(_, Said::Pick(v))) => v.first().cloned(),
                _ => None,
            });
            let said: Vec<Ref> = said.collect();
            let have = self.lent.iter().filter(|l| l.seat == seat);
            if !have.map(|l| &l.of).eq(&said) {
                self.lent.retain(|l| l.seat != seat);
                let mut ids: Vec<ObjectId> = Vec::new();
                for of in said {
                    let Some(id) = self.source_of_mana(g, &of, &ids) else {
                        continue;
                    };
                    ids.push(id);
                    self.lent.push(Lent {
                        seat,
                        of,
                        id,
                        since: events(g),
                    });
                }
            }
            let ids = self.lent.iter().filter(|l| l.seat == seat);
            let ids: Vec<ObjectId> = ids.map(|l| l.id).collect();
            lock(&self.mana).insert(p, ids);
        }
    }

    /// Nothing is being paid for any more.
    pub fn no_payment(&mut self) {
        self.lent.clear();
        self.paid.clear();
        self.held.clear();
        lock(&self.mana).clear();
    }

    /// Whether these are all sources of mana that have been named to pay from.
    pub fn pays(&self, g: &Game, v: &[(Ref, u32)]) -> bool {
        let is = |r: &Ref| {
            let id = self.names.find(g, r).and_then(|e| e.object());
            id.is_some_and(|id| self.sourced.contains(&id))
        };
        !v.is_empty() && v.iter().all(|(r, _)| is(r))
    }

    pub fn is_seat(&self, g: &Game, r: &Ref, seat: usize) -> bool {
        matches!(self.names.find(g, r), Some(Entity::Player(p)) if p.idx() == seat)
    }

    fn is_player(&self, g: &Game, r: &Ref) -> bool {
        matches!(self.names.find(g, r), Some(Entity::Player(_)))
    }

    /// Whether a question's text names this.
    fn in_words(&self, g: &Game, text: &str, r: &Ref) -> bool {
        match self.names.find(g, r) {
            None => false,
            Some(Entity::Player(p)) => players_in(text).any(|n| n == p.idx()),
            Some(Entity::Object(o)) => names_in(g, text, o),
        }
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
            // (Counters of the kind +1/+1: what sets them apart are the signs.)
            if w.contains('/') {
                let mut v = (0..options.len()).filter(|i| options[*i].contains(w));
                let first = v.next()?;
                return v.next().is_none().then_some(first);
            }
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
            // ("Put it on top of your library", "Pay 4 life".)
            Move::Pay(b, _)
                if options.len() == 2
                    && options.iter().filter(|o| o.starts_with("Pay ")).count() == 1 =>
            {
                let pays = options[1].starts_with("Pay ");
                Fit::Yes(Answer::Index(usize::from(*b == pays)), None)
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
                Said::Word(w) if *t == Topic::Symbol => {
                    if !prompt.starts_with("How will you pay") && !prompt.contains("mana type") {
                        return Fit::No;
                    }
                    let life = |o: &String| o.ends_with(" life");
                    let generic = |o: &String| o.trim_matches(['{', '}']).parse::<u32>().is_ok();
                    let typed = |o: &String| o.len() == 3 && o.starts_with('{') && !generic(o);
                    let is: &dyn Fn(&String) -> bool = match w.as_str() {
                        "PaysLife" => &life,
                        // (The mana that is in such a cost: colorless.)
                        "PaysGeneric" if prompt.contains("mana type") => {
                            return at(mana_option(options, "C"), "C");
                        }
                        "PaysGeneric" => &generic,
                        "PaysMana" | "PaysTyped" => &typed,
                        w => return at(mana_option(options, w), w),
                    };
                    let mut v = (0..options.len()).filter(|i| is(&options[*i]));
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
                // (By which permission: by what gives it.)
                Said::Pick(_)
                    if (*t == Topic::Permission) != prompt.contains("permission you're using") =>
                {
                    Fit::No
                }
                Said::Pick(v)
                    if matches!(
                        t,
                        Topic::Choose | Topic::Vote | Topic::Copy | Topic::Permission
                    ) =>
                {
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
                        let whose = format!("{:?}'s {}", o.controller, o.chars.name);
                        if let Some(i) = options.iter().position(|x| *x == whose) {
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
        let down = |o: &str| {
            let of = o
                .split_once(": ")
                .and_then(|x| x.1.strip_prefix("face-down pile of "));
            let n = of.and_then(|n| n.split(' ').next());
            !cards.is_empty() && n == Some(cards.len().to_string().as_str())
        };
        let is = |o: &String| {
            let of = o.split_once(": ").map_or("", |x| x.1);
            if cards.is_empty() {
                return of == "(empty)";
            }
            // (A name may have a comma in it.)
            let mut want = names.join(", ");
            let mut have: Vec<char> = of.chars().collect();
            let mut need: Vec<char> = want.drain(..).collect();
            have.sort_unstable();
            need.sort_unstable();
            have == need
        };
        // (The one that isn't seen, if they aren't those of one that is.)
        let seen: Vec<usize> = (0..options.len()).filter(|i| is(&options[*i])).collect();
        let hidden = (0..options.len()).filter(|i| down(&options[*i]));
        match (seen.as_slice(), hidden.collect::<Vec<_>>().as_slice()) {
            ([i], _) | ([], [i]) => Fit::Yes(Answer::Index(*i), None),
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
            let i = if let (None, Ref::Named(n, nth)) = (e, r) {
                // (What is just entering comes after those of its name that are there.)
                let there = self.names.how_many(g, n);
                let name = |i: &usize| {
                    let own = items[*i].rsplit_once(" #").map_or(&*items[*i], |(n, _)| n);
                    same_word(own, n)
                };
                let nth = (*nth as usize).checked_sub(there + 1);
                nth.and_then(|j| (0..items.len()).filter(name).nth(j))
                    .filter(free)
            } else if of.len() == items.len() {
                // (What has left is known by what it was or by what it became.)
                let is = |a: ObjectId, b: ObjectId| a == b || g.current(a) == g.current(b);
                (0..items.len())
                    .filter(free)
                    .find(|i| e.is_some_and(|e| is(of[*i], e)))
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
                let i = self.way(more.len(), Loose::Question, format!("whom {v:?} attack"));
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
            // (A card of a pile that is shuffled may be said as it was before it was exiled.)
            if let (Ref::Label(_), None) = (r, there(self, r)) {
                let was = self.names.find_ever(g, r).and_then(|e| e.object());
                let now = was.map(|o| g.current(o)).filter(|o| library.contains(o));
                if let Some(o) = now {
                    out.push(Names::id(&Entity::Object(o)));
                    continue;
                }
            }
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

    /// Which entry of the moment says the order of these cards: the first that names them and
    /// no others, else the first that names an order. (Whose library is shuffled first, where
    /// several are, nobody can tell.)
    fn shuffled_to(&mut self, g: &Game, c: &Chance, q: &[Entry]) -> Option<usize> {
        let (Chance::Shuffle { cards } | Chance::Bottom { cards }) = c else {
            return None;
        };
        let now = q.iter().take_while(|e| !takes_priority(&e.what)).count();
        let mut says = q.iter().enumerate().filter_map(|(i, e)| match &e.what {
            What::Do(Move::Say(Topic::Shuffle, Said::Pick(v))) => Some((i, v)),
            _ => None,
        });
        let notes = self.loose.len();
        let same = |s: &mut Self, v: &[Ref]| {
            let v = s.of_library(g, cards, v);
            s.loose.truncate(notes);
            let v = s.picked(g, &v).unwrap_or_default();
            v.len() == cards.len()
                && v.iter()
                    .all(|e| matches!(e, Entity::Object(o) if cards.contains(o)))
        };
        let first = says.clone().next()?.0;
        let fits = says.find(|(i, v)| *i < now && same(self, v));
        Some(fits.map_or(first, |(i, _)| i))
    }

    /// How something left to chance turns out: the active player's next entry for it.
    fn chance(&mut self, g: &Game, c: &Chance) -> Option<Answer> {
        let k = key(g, g.turn.active.idx());
        let q = self.queues.get(&k)?.clone();
        let mut gone = 0;
        let order = self.shuffled_to(g, c, &q);
        for (i, e) in q.iter().enumerate() {
            if order.is_some_and(|n| i != n) {
                continue;
            }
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
                    Chance::Shuffle { cards: library } | Chance::Bottom { cards: library },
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
                    // (Cards milled with one that is shuffled in are there no longer.)
                    if !library.is_empty() && library.iter().all(|o| order.contains(o)) {
                        for o in order.iter().filter(|o| !library.contains(o)) {
                            let who = self.names.show(g, Entity::Object(*o));
                            let what = format!("{who} isn't there any more to be shuffled");
                            self.loose.push((Loose::Chance, what));
                        }
                        order.retain(|o| library.contains(o));
                    }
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
                    // (The last one there is isn't chosen at random.)
                    if v.len() < *n && from.len() == *n {
                        let left = from.iter().filter(|e| !v.contains(e)).copied();
                        let left: Vec<Entity> = left.collect();
                        v.extend(left);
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

/// How many ways to choose several things at once are tried.
const MOST_SUBSETS: usize = 12;

/// Every choice of `n` of these.
fn subsets(of: &[Entity], n: usize) -> Vec<Vec<Entity>> {
    match (n, of) {
        (0, _) => vec![vec![]],
        (_, []) => vec![],
        (_, [first, rest @ ..]) => {
            let mut all = subsets(rest, n - 1);
            all.iter_mut().for_each(|v| v.insert(0, *first));
            all.extend(subsets(rest, n));
            all
        }
    }
}

/// The targets of a spell or ability on the stack.
fn targets_now(g: &Game, id: ObjectId) -> Vec<Entity> {
    let Some(s) = g.obj(id).stack.as_ref() else {
        return vec![];
    };
    let all = s.chosen.iter().flat_map(|m| &m.targets);
    all.flatten().copied().collect()
}

/// Whether an optional cost is of any number of things.
fn of_any_number(name: &str) -> bool {
    name.contains("any number of") || name.contains("any amount of")
}

/// The seats a question's text names ("P2").
fn players_in(text: &str) -> impl Iterator<Item = usize> + '_ {
    let words = text.split(|c: char| !c.is_alphanumeric());
    words.filter_map(|w| w.strip_prefix('P')?.parse().ok())
}

/// Whether a text names an object as questions do, by its number if that is said.
fn names_in(g: &Game, text: &str, o: ObjectId) -> bool {
    let name = g.obj(o).chars.name.as_str();
    let number = format!(" {o}");
    !name.is_empty()
        && text.match_indices(name).any(|(i, _)| {
            let rest = &text[i + name.len()..];
            match rest.strip_prefix(&number) {
                Some(r) => !r.starts_with(|c: char| c.is_ascii_digit()),
                None => !rest.starts_with(" #") && !rest.starts_with(char::is_alphanumeric),
            }
        })
}

/// Whether a text names any player, or any permanent.
fn in_words_any(g: &Game, text: &str, player: bool) -> bool {
    match player {
        true => players_in(text).next().is_some(),
        false => g.battlefield.iter().any(|o| names_in(g, text, *o)),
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

/// The one option that is this mana, two letters or more.
fn mana_group(options: &[String], letters: &str) -> Option<usize> {
    let sorted = |s: String| {
        let mut v: Vec<char> = s.chars().collect();
        v.sort_unstable();
        v
    };
    let made = |o: &String| {
        let all = o.split('{').skip(1);
        all.filter_map(|x| x.split_once('}').map(|x| x.0)).collect()
    };
    let want = sorted(letters.to_string());
    let mut v = (0..options.len()).filter(|i| sorted(made(&options[*i])) == want);
    let first = v.next().filter(|_| letters.len() > 1)?;
    v.next().is_none().then_some(first)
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

/// What a target is, whichever player's it is of a target for each player ("(for P2)").
fn for_all(text: &str) -> &str {
    text.rsplit_once(" (for P").map_or(text, |(t, _)| t)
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
