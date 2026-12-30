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
use mtg_engine::game::Game;
use mtg_engine::object::StackKind;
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
    pub refused: bool,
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
    pub failures: Vec<String>,
    pub loose: Vec<(Loose, String)>,
    pub trace: Vec<String>,
    /// A question that only something the format can't say answers.
    pub unread: Option<String>,
    pub mana: Arc<Mutex<ManaFrom>>,
    /// The sources said for payments since the last priority, which must all be used.
    pub sources: Vec<ObjectId>,
    /// Entries used along with the one that fits, by their places.
    also: Vec<usize>,
    /// An answer the format has no words for that nobody asked for.
    pub unread_left: Option<String>,
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The question whether to choose new targets for a copy at all.
const NEW_TARGETS: &str = "Choose new targets for the copy?";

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
        let used = s.scheduled(g, self.seat, d, Ask::OneWay);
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
fn behind(g: &Game, id: ObjectId) -> ObjectId {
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
            | Move::PlayLand(_)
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
    fn at(&self, g: &Game) -> String {
        format!("T{} {:?}", g.turn.number, g.turn.step)
    }

    pub fn fail(&mut self, g: &Game, what: String) {
        let at = self.at(g);
        self.failures.push(format!("{at} {what}"));
    }

    fn answer(&mut self, g: &Game, me: usize, d: &Decision) -> Answer {
        if self.unread.is_some() || self.impossible.is_some() {
            return Answer::Default;
        }
        if let Some(a) = self.of_action(g, me, d) {
            return a;
        }
        // (What can be answered in one way only isn't asked for in the timeline's terms.)
        let only = one_way(d).or_else(|| self.own_dungeon(me, d));
        let ask = match only {
            Some(_) => Ask::OneWay,
            None => Ask::Open,
        };
        if let Some(a) = self.scheduled(g, me, d, ask).or(only) {
            return a;
        }
        self.unanswered(g, me, d)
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
        let ours = match d {
            Decision::Order { .. } | Decision::ChooseReplacement { .. } => true,
            Decision::ChooseOption { prompt, .. } => {
                prompt.contains("How will you pay") || prompt.contains("permission you're using")
            }
            Decision::YesNo { prompt, .. } => prompt == NEW_TARGETS,
            _ => false,
        };
        let what = brief(&format!("{d:?}"), 300);
        if ours {
            self.loose.push((Loose::Question, what));
            return Answer::Default;
        }
        let k = key(g, me);
        let queue = self.queues.get(&k).map(Vec::as_slice).unwrap_or(&[]);
        let unread = queue.iter().find_map(|e| match &e.what {
            What::Do(Move::Say(_, Said::Unread(p))) | What::Refuse(Move::Say(_, Said::Unread(p))) => {
                Some(p.clone())
            }
            _ => None,
        });
        if let Some(p) = unread {
            self.unread = Some(format!("answer {p}"));
            return Answer::Default;
        }
        if let Some(a) = self.doing.as_ref().filter(|a| a.refused) {
            self.impossible = Some(format!("{}: nothing says {what}", a.what));
            return Answer::Default;
        }
        let next = queue.iter().find(|e| !matches!(e.what, What::Check(_)));
        let next = next.map_or("nothing".to_string(), |e| brief(&format!("{:?}", e.what), 160));
        let name = &self.names.players[me];
        self.fail(g, format!("{name} is asked {what}; the scenario says {next}"));
        Answer::Default
    }

    /// The answer among what goes with the action being taken.
    fn of_action(&mut self, g: &Game, me: usize, d: &Decision) -> Option<Answer> {
        let mut doing = self.doing.take()?;
        let a = match doing.player == me {
            true => self.of_choices(g, &mut doing.left, d),
            false => None,
        };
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
                    let all: Vec<Option<Entity>> = t.iter().map(|r| self.names.find(g, r)).collect();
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
                Some(match self.slot(g, &c.slots, d) {
                    Ok(n) => {
                        let mut e = Vec::new();
                        for i in n.into_iter().rev() {
                            let (_, r) = c.slots.remove(i);
                            e.splice(0..0, r.iter().filter_map(|r| self.names.find(g, r)));
                        }
                        fits(Answer::Entities(e))
                    }
                    Err(e) => Err(e),
                })
            }
            Decision::ChooseModes { .. } => {
                let m = c.modes.take()?;
                Some(fits(Answer::Indices(m)))
            }
            Decision::ChooseX { .. } => {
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
            Decision::ChooseOption { options, .. } => {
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
                let r = &slots[*i].1;
                r.len() >= *min as usize
                    && r.len() <= *max as usize
                    && r.iter()
                        .all(|r| self.names.find(g, r).is_some_and(|e| candidates.contains(&e)))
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
                return Err(format!(
                    "can't target {:?} ({})",
                    slots[0],
                    brief(text, 80)
                ));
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
        match fits.as_slice() {
            [i] => Ok(vec![*i]),
            _ => {
                // The rest of the slots' names may rule out all but one.
                let names: Vec<&str> = could.iter().map(|i| slots[*i].0.as_str()).collect();
                self.unread = Some("targets that can't be told apart".into());
                Err(format!("which of {names:?} is {t:?}?"))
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
                            if !self.names.find_ever(g, r).is_some_and(|x| about.contains(&x)) {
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
                        (Fit::Illegal(w), false) => illegal.push(w),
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
                            let mut gone = std::mem::take(&mut self.also);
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
        let mut out = Vec::new();
        if let Some(s) = source_of(d) {
            for id in [s, behind(g, s)] {
                out.push(id);
                let mut x = id;
                while let Some(n) = g.obj(x).prev {
                    out.push(n);
                    x = n;
                }
                out.push(g.current(id));
            }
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
        let legal = |a: Answer, rest: Option<Move>| match misfit(d, &a) {
            None => Fit::Yes(a, rest),
            Some(e) => Fit::Illegal(format!("{e}: {}", brief(&format!("{m:?} for {d:?}"), 400))),
        };
        match (d, m) {
            (Decision::ChooseTargets { .. }, Move::Targets(slots)) => {
                if slots.is_empty() {
                    return Fit::No;
                }
                match self.slot(g, slots, d) {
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
                match said {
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
                    Said::Yes if matches!(t, Topic::May | Topic::OptionalCost) && *min == 0 && !targets => {
                        let q = self.queues.get(k).cloned().unwrap_or_default();
                        for (j, e) in q.iter().enumerate().skip(i + 1) {
                            if takes_priority(&e.what) {
                                break;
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
            (Decision::ChooseEntities { .. }, Move::AttackTarget(r)) => {
                match self.picked(g, std::slice::from_ref(r)) {
                    Err(e) => Fit::Illegal(e),
                    Ok(v) => legal(Answer::Entities(v), None),
                }
            }
            (Decision::YesNo { prompt, .. }, m) => self.yes_no(g, k, prompt, m),
            (Decision::OptionalCost { repeatable, .. }, Move::Say(t, said)) => {
                let n = match (t, said) {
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
            (Decision::NameCard { .. }, Move::Say(Topic::Word, Said::Word(w))) => {
                match mtg_engine::card::CardDb::global().get(w) {
                    Some(_) => legal(Answer::Text(w.clone()), None),
                    None => Fit::Illegal(format!("no card is named {w:?}")),
                }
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
                let away: Vec<ObjectId> = match self.picked(g, away) {
                    Ok(v) => v.iter().filter_map(|e| e.object()).collect(),
                    Err(e) => return Fit::Illegal(e),
                };
                let mut on_top: Vec<ObjectId> = match self.picked(g, top) {
                    Ok(v) => v.iter().filter_map(|e| e.object()).collect(),
                    Err(e) => return Fit::Illegal(e),
                };
                if on_top.is_empty() {
                    on_top = cards.iter().filter(|c| !away.contains(c)).copied().collect();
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
            (Decision::Order { items, .. }, Move::Say(_, Said::Ordered(v))) => {
                self.order(g, items, v)
            }
            (Decision::Order { items, .. }, Move::Say(Topic::Look, Said::Split(away, top)))
                if away.is_empty() || top.is_empty() =>
            {
                let v = if away.is_empty() { top } else { away };
                self.order(g, items, v)
            }
            (Decision::DeclareAttackers { options }, Move::Attack(v)) => {
                self.attack(g, k, options, v)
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
        if let Some(e) = v.iter().find(|e| !candidates.contains(e)) {
            return Fit::Illegal(format!(
                "{} isn't among {}",
                self.names.show(g, *e),
                brief(&format!("{d:?}"), 300)
            ));
        }
        let mut rest = None;
        if v.len() > max as usize && max > 0 {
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
        let a = Answer::Entities(v);
        if let Some(e) = misfit(d, &a) {
            return Fit::Illegal(format!("{e}: {}", brief(&format!("{a:?} for {d:?}"), 400)));
        }
        self.also = used;
        Fit::Yes(a, rest)
    }

    fn yes_no(&mut self, g: &Game, k: &Key, prompt: &str, m: &Move) -> Fit {
        let yes = |b: bool| Fit::Yes(Answer::Bool(b), None);
        match m {
            Move::Targets(_) if prompt == NEW_TARGETS => {
                Fit::Yes(Answer::Bool(true), Some(m.clone()))
            }
            Move::Pay(b, c) => {
                if *b {
                    self.pay_from(g, k, c.mana.as_deref().unwrap_or(&[]));
                }
                yes(*b)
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
                    n => Fit::Yes(
                        Answer::Bool(true),
                        Some(Move::Say(*t, Said::Number(n - 1))),
                    ),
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
                    Topic::Choose
                    | Topic::Copy
                    | Topic::Search
                    | Topic::Sacrifice
                    | Topic::Discard,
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
        self.sources.extend(ids.iter().copied());
        let mut m = lock(&self.mana);
        m.entry(PlayerId(k.2 as u8)).or_default().extend(ids);
    }

    fn option(&mut self, g: &Game, d: &Decision, options: &[String], m: &Move) -> Fit {
        let at = |i: Option<usize>, what: &str| match i {
            Some(i) => Fit::Yes(Answer::Index(i), None),
            None => Fit::Illegal(format!("{what:?} isn't among {}", brief(&format!("{d:?}"), 400))),
        };
        let word = |w: &str| {
            let exact = options.iter().position(|o| same_word(o, w));
            let w = w.to_lowercase();
            exact.or_else(|| {
                let has = |o: &String| {
                    o.to_lowercase()
                        .split(|c: char| !c.is_alphanumeric())
                        .any(|x| x == w)
                };
                let mut v = (0..options.len()).filter(|i| has(&options[*i]));
                let first = v.next()?;
                v.next().is_none().then_some(first)
            })
        };
        let yes = |b: bool| {
            let (y, n) = (word("yes"), word("no"));
            match (y, n) {
                (Some(y), Some(n)) => Fit::Yes(Answer::Index(if b { y } else { n }), None),
                _ => Fit::No,
            }
        };
        match m {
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
                            (!rest.is_empty())
                                .then(|| Move::Say(*t, Said::Words(rest.to_vec()))),
                        ),
                    },
                },
                Said::Word(w) if *t == Topic::ManaType => at(mana_option(options, w), w),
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
                    let Ok(e) = self.picked(g, v) else {
                        return Fit::No;
                    };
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
        let mut out: Vec<usize> = Vec::new();
        for r in v {
            let e = self.names.find_ever(g, r).and_then(|e| e.object());
            let free = |i: &usize| !out.contains(i);
            let i = if of.len() == items.len() {
                (0..items.len()).filter(free).find(|i| Some(of[*i]) == e)
            } else {
                let name = e.map(|e| g.obj(e).chars.name.to_string());
                (0..items.len())
                    .filter(free)
                    .find(|i| name.as_ref().is_some_and(|n| same_word(&items[*i], n)))
            };
            match i {
                Some(i) => out.push(i),
                None => return Fit::Illegal(format!("{r:?} isn't among {items:?}")),
            }
        }
        Fit::Yes(Answer::Indices(out), None)
    }

    fn attack(
        &mut self,
        g: &Game,
        k: &Key,
        options: &[(ObjectId, Vec<Entity>)],
        v: &[Ref],
    ) -> Fit {
        let ids = match self.picked(g, v) {
            Ok(v) => v,
            Err(e) => return Fit::Illegal(e),
        };
        let mut decl = Vec::new();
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
                        let mine = e.source.as_ref().map(|s| {
                            self.names.find(g, s) == Some(Entity::Object(id))
                        });
                        (mine == own.then_some(true)).then_some((i, r))
                    }
                    _ => None,
                })
            };
            let target = match said(true).or_else(|| said(false)) {
                Some((i, r)) => {
                    used.push(i);
                    self.names.find(g, r)
                }
                None if to.len() == 1 => Some(to[0]),
                None => {
                    self.fail(g, format!("which of {to:?} {v:?} attacks isn't said"));
                    to.first().copied()
                }
            };
            match target {
                Some(t) => decl.push((id, t)),
                None => return Fit::Illegal("what is attacked isn't there".into()),
            }
        }
        if !combat::attack_declaration_legal(g, options, &decl) {
            return Fit::Illegal(format!("the attack isn't legal: {v:?}"));
        }
        self.also = used;
        Fit::Yes(Answer::Attackers(decl), None)
    }

    /// How something left to chance turns out: the active player's next entry for it.
    fn chance(&mut self, g: &Game, c: &Chance) -> Option<Answer> {
        let k = key(g, g.turn.active.idx());
        let q = self.queues.get(&k)?.clone();
        let mut gone = 0;
        for (i, e) in q.iter().enumerate() {
            let i = i - gone;
            if let (Chance::Pick { from, .. }, What::Refuse(Move::Say(Topic::Random, Said::Pick(v)))) =
                (c, &e.what)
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
                (Chance::Shuffle { library }, Topic::Shuffle, Said::Pick(v)) => {
                    let v = match self.picked(g, v) {
                        Ok(v) => v,
                        Err(e) => {
                            self.fail(g, format!("shuffle: {e}"));
                            return None;
                        }
                    };
                    let mut have: Vec<ObjectId> = v.iter().filter_map(|e| e.object()).collect();
                    let mut want = library.clone();
                    have.sort_unstable();
                    want.sort_unstable();
                    if have != want {
                        let have = v.len();
                        let want = want.len();
                        self.fail(g, format!("shuffle: {have} cards said, {want} there"));
                        return None;
                    }
                    Answer::Entities(v)
                }
                (Chance::Die { .. }, Topic::Die, Said::Number(n)) => Answer::Number(*n),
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
        let mut v = (0..options.len()).filter(|i| {
            options[*i].contains(&sym) || options[*i].to_lowercase().contains(word)
        });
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
