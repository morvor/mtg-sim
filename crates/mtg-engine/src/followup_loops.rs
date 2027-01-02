//! The instructions prevention and replacement effects leave for after an event (CR 615.5),
//! and the loops they can form, all inside one resolution or one damage event.
//!
//! "If damage is prevented this way, ~ deals that much damage to ...": the rest of the
//! prevention effect takes place immediately, as an event of its own, which another
//! prevention effect can prevent and answer in the same way (two Comeuppances, one on each
//! side; two Channel Harms targeting each other's creatures). [`run`] performs such a chain
//! one instruction after another rather than each inside the one before, so that a long one
//! (Divine Deflection with a large X answering a Comeuppance 1 damage at a time) needs no
//! more stack than a short one.
//!
//! No player receives priority meanwhile, so neither [`Game::check_mandatory_loop`] nor the
//! settle loop's limit sees a chain without an end. Each instruction is recorded
//! ([`Performed`]) with the instruction that caused it, the game state it began in and the
//! choices players made while it was performed: whether to take a "you may", and which of
//! several replacement effects to apply (CR 616.1). The chain is a loop when an instruction
//! begins in the state an earlier one of the chain began in, or when [`LIMIT`] instructions
//! have led to one another without anything running out (a chain in which the damage grows,
//! or one more ability has triggered, each time around never repeats a state). Then:
//!
//! * the active player, or else the first player in turn order, who can still give an
//!   answer they haven't given since the loop began must do so before it comes around again
//!   (CR 733.3): which one is up to them;
//! * without such a player, those who went back to the answers that keep the loop going
//!   repeat the ones after which the damage was less, if any, until it ends
//!   ([`ending_round`]);
//! * without those the loop is one of mandatory actions "with no way to stop", and the game
//!   is a draw (CR 104.4b, 733.4; with the limited range of influence option, for the
//!   players involved and those in their ranges, 104.4f).
//!
//! A chain whose damage gets smaller each time around isn't a loop: it ends on its own.
//! Each chain an event begins is looked at on its own.
//!
//! See register `prevention-followup-loops`.

use crate::ability::{vars, AbilityKind, Effect, TriggerCond};
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::*;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::{Hash, Hasher};

/// Instructions in a chain before repeated states are looked for: most end on their own
/// before this.
const MIN_LEN: usize = 2;

/// How many instructions, each caused by the one before, are performed without anything
/// running out before the chain counts as endless though no state came up again.
const LIMIT: usize = 1_000;

/// How many more a chain that reached [`LIMIT`] gets to end after a player chose
/// differently.
const MORE: usize = 100;

/// A chain that deals this much damage and has come around counts as endless, too: it grows
/// each time around, by doubling perhaps (Furnace of Rath), and what ends it can make that
/// many tokens or counters, or draw that many cards.
const LARGE: i32 = 1_000;

/// [`MORE`], once a chain is [`LARGE`].
const MORE_LARGE: usize = 10;

/// How many more times around a chain whose damage gets smaller each time may take to end.
const MOST_ROUNDS: i32 = 10_000;

/// How often players are told to choose differently without anything running out before the
/// game is a draw whatever else they could choose.
const MOST_STOPS: usize = 1_000;

/// One instruction begun.
#[derive(Clone, Debug)]
struct Performed {
    /// The instruction that caused it, unless something ran out in between.
    cause: Option<usize>,
    /// How many instructions led to it, following `cause` ([`LIMIT`]).
    length: usize,
    /// The first instruction of the loop it's part of, once one was noticed.
    loop_from: Option<usize>,
    /// The game state it began in (once `length` reaches [`MIN_LEN`]).
    state: Option<u64>,
    /// The instruction and the event it follows, whatever the amount.
    about: u64,
    /// How many events weren't checked for triggers yet as it began.
    events: usize,
    /// How many abilities the instructions leading to it made trigger ([`triggered_since`]).
    triggered: usize,
    /// What was left of the prevention and replacement effects that are used up.
    left: Left,
    /// The damage it is about.
    amount: i32,
    /// The least damage an instruction leading to it was about, or it is.
    least: i32,
    /// The damage is less than the last time the instruction came around.
    less: bool,
    /// Whose instruction it is.
    controller: PlayerId,
    /// What players chose while it was performed (not counting the instructions it caused).
    choices: Vec<Choice>,
}

/// A choice a player made among several answers.
#[derive(Clone, Debug)]
struct Choice {
    player: PlayerId,
    /// What was asked, and at which point of which instruction (`Performed::about`).
    question: u64,
    answers: usize,
    picked: usize,
}

/// A question asked since a loop began.
struct Asked {
    player: PlayerId,
    answers: usize,
    /// The answers given and, for each, the question that came up next.
    given: BTreeMap<usize, Option<u64>>,
    latest: usize,
}

/// For each prevention or replacement effect with a number of uses or an amount of damage:
/// its id, and how much and how many are left.
type Left = Vec<(u32, Option<u32>, Option<u32>)>;

/// The player who must choose differently (CR 733.3).
#[derive(Clone, Copy, Debug)]
struct Breaker {
    player: PlayerId,
    /// The instruction that began as they were told to: they have until the loop comes
    /// around again.
    from: usize,
}

/// The chains of instructions being performed.
#[derive(Clone, Debug, Default)]
pub struct FollowupLoop {
    /// Every instruction begun since the first event was performed.
    begun: Vec<Performed>,
    /// The one being performed.
    current: Option<usize>,
    breaker: Option<Breaker>,
    /// See [`MOST_STOPS`].
    stops: usize,
    /// How often the damage an instruction is about began to get smaller each time around.
    turns: usize,
    /// The answers, by question, that players who gave every answer must repeat to end the
    /// loop (CR 733.3): those of a round after which the damage was less.
    repeat: BTreeMap<u64, usize>,
    /// The instruction that began as they were told to.
    repeat_from: usize,
    /// Those they repeated since the loop began.
    repeated: BTreeSet<BTreeMap<u64, usize>>,
    /// The damage the instruction being performed is about to deal is the last thing it
    /// does: what prevention effects leave for after that damage waits until the
    /// instruction is done ([`run`] performs it then).
    pub(crate) damage_is_last: bool,
}

/// An instruction waiting to be performed.
struct Waiting {
    ctx: Ctx,
    effect: Effect,
    cause: Option<usize>,
    /// For a sequence already begun: its place among those begun and its next step.
    begun: Option<(usize, usize)>,
}

/// Performs the instructions waiting in [`Game::post_replacement_effects`] (from
/// [`Game::rider_floor`] on) in the order they were queued. Those queued while one is
/// performed come right after what queued them, before the rest.
pub(crate) fn run(g: &mut Game) {
    if g.post_replacement_effects.len() <= g.rider_floor {
        return;
    }
    let outer = g.end.followups.current;
    let mut waiting: VecDeque<Waiting> = VecDeque::new();
    let mut cause = outer;
    let mut applied = Vec::new();
    loop {
        let floor = g.rider_floor.min(g.post_replacement_effects.len());
        let queued = g.post_replacement_effects.split_off(floor);
        for (mut ctx, effect) in queued.into_iter().rev() {
            if ctx.repl_applied.is_empty() {
                ctx.repl_applied.clone_from(&applied);
            }
            waiting.push_front(Waiting {
                ctx,
                effect,
                cause,
                begun: None,
            });
        }
        let Some(mut w) = waiting.pop_front() else {
            break;
        };
        let (me, step) = match w.begun {
            Some(b) => b,
            None => {
                follow_it(g, &mut w.ctx);
                match begin(g, &w.effect, &w.ctx, w.cause) {
                    Some(me) => (me, 0),
                    None => continue,
                }
            }
        };
        g.end.followups.current = Some(me);
        // CR 614.5: the replacement effects that already applied to the event this
        // effect replaced don't apply to the events it causes.
        applied = std::mem::take(&mut w.ctx.repl_applied);
        if !applied.is_empty() {
            g.repl_context.push(applied.clone());
        }
        let more = crate::reveal::until_done(g, |g| perform(g, &w.effect, step, &mut w.ctx));
        if !applied.is_empty() {
            g.repl_context.pop();
        }
        g.end.followups.current = outer;
        cause = Some(me);
        if more {
            w.ctx.repl_applied.clone_from(&applied);
            w.begun = Some((me, step + 1));
            waiting.push_front(w);
        }
    }
    if outer.is_none() {
        g.end.followups = FollowupLoop::default();
    }
}

/// [`crate::replacement::FOLLOW_IT`]: "it" is the object the event moved, as it is now: each
/// of the cards a melded or merged permanent became (CR 713.8c, 731.3c).
fn follow_it(g: &Game, ctx: &mut Ctx) {
    if ctx.nums.remove(&crate::replacement::FOLLOW_IT).is_none() {
        return;
    }
    if let Some(it) = ctx.vars.get_mut(&vars::IT) {
        let now = it.iter().flat_map(|e| match e {
            Entity::Object(o) => crate::merge::found_objects(g, g.current(*o))
                .into_iter()
                .map(Entity::Object)
                .collect(),
            p => vec![*p],
        });
        *it = now.collect();
    }
}

/// Performs `e`, or its step `step` if it's a sequence with a step that deals damage: what
/// that damage causes takes place before the next step (CR 615.5). Whether steps are left.
fn perform(g: &mut Game, e: &Effect, step: usize, ctx: &mut Ctx) -> bool {
    let (part, steps) = match e {
        Effect::Seq(v) if performed_in_steps(v) => (&v[step], Some(v)),
        _ => (e, None),
    };
    g.end.followups.damage_is_last = ends_with_damage(part);
    let more = match steps {
        Some(v) => g.exec_step(v, step, ctx, None) && step + 1 < v.len(),
        None => {
            g.exec(e, ctx);
            false
        }
    };
    g.end.followups.damage_is_last = false;
    more
}

/// Whether the steps of a sequence are separate instructions (`Game::exec` performs some
/// sequences as a whole) and what one of them causes has to wait for it.
fn performed_in_steps(v: &[Effect]) -> bool {
    v.iter().any(ends_with_damage) && !crate::trigger_timing::happens_together(v)
}

/// Whether `e` deals damage and does nothing after it.
fn ends_with_damage(e: &Effect) -> bool {
    match e {
        Effect::DealDamage { .. } => true,
        Effect::May { effect, .. } => ends_with_damage(effect),
        Effect::If {
            then, otherwise, ..
        } => ends_with_damage(then) && matches!(**otherwise, Effect::Noop),
        _ => false,
    }
}

/// Records that `e` begins, and returns its place among those begun. `None` if it isn't
/// performed: the game is over, or it would be another round of a loop that made it a draw
/// (for its controller, at least).
fn begin(g: &mut Game, e: &Effect, ctx: &Ctx, cause: Option<usize>) -> Option<usize> {
    if g.is_over() {
        return None;
    }
    if cause.is_none() {
        // Another chain begun by the same event: nobody has given an answer in it yet.
        let f = &mut g.end.followups;
        (f.stops, f.turns) = (0, 0);
        f.repeat.clear();
        f.repeated.clear();
    }
    let mut new = Performed {
        cause: None,
        length: 0,
        loop_from: None,
        state: None,
        about: about(e, ctx),
        events: g.events.len(),
        triggered: 0,
        left: what_is_left(g),
        amount: ctx.event.as_ref().map_or(0, |i| i.amount),
        least: ctx.event.as_ref().map_or(i32::MAX, |i| i.amount),
        less: false,
        controller: ctx.controller,
        choices: vec![],
    };
    if let Some(before) = cause.and_then(|i| g.end.followups.begun.get(i)) {
        if !used_up(&before.left, &new.left) && before.least <= new.least {
            new.cause = cause;
            new.length = before.length + 1;
            new.loop_from = before.loop_from;
            new.least = before.least;
        } else {
            g.end.followups.stops = 0;
            g.end.followups.turns = 0;
            g.end.followups.repeated.clear();
        }
    }
    // A chain whose damage gets smaller each time around ends on its own, whatever amounts it
    // was about before (if it takes less than [`MOST_ROUNDS`] more).
    let f = &g.end.followups;
    let last = f.chain(new.cause).find(|i| f.begun[*i].about == new.about);
    let last = last.map_or((0, false), |i| (f.begun[i].amount, f.begun[i].less));
    let by = last.0 - new.amount;
    new.less = by > 0;
    if new.less && !last.1 {
        g.end.followups.turns += 1;
    }
    let ending = new.less && new.amount / by < MOST_ROUNDS && g.end.followups.turns <= MORE;
    let told = g.end.followups.breaker.take();
    if new.length >= MIN_LEN {
        if g.dirty {
            g.recompute();
        }
        if let Some(before) = new.cause.and_then(|i| g.end.followups.begun.get(i)) {
            new.triggered = before.triggered + triggered_since(g, before.events);
        }
        new.state = Some(state_of(g, e, ctx, new.triggered));
        let round = if ending {
            None
        } else {
            last_round(&g.end.followups, &mut new)
        };
        if let Some(round) = round {
            // (They have until the loop comes around again.)
            let since = |i: usize| round[..round.len() - 1].contains(&i);
            let f = &mut g.end.followups;
            if !since(f.repeat_from) {
                f.repeat.clear();
            }
            if f.repeat.is_empty() {
                let told = told.filter(|b| since(b.from));
                let b = told.or_else(|| next_breaker(g, &round, &new));
                let f = &mut g.end.followups;
                f.breaker = b;
                if b.is_none() {
                    f.repeat = ending_round(f, &new);
                    f.repeat_from = f.begun.len();
                    if f.repeat.is_empty() {
                        let involved = round.iter().map(|i| f.begun[*i].controller).collect();
                        g.loop_is_a_draw(involved);
                        return None;
                    }
                    f.repeated.insert(f.repeat.clone());
                }
            }
        }
    }
    let begun = &mut g.end.followups.begun;
    begun.push(new);
    Some(begun.len() - 1)
}

/// The answers players gave, by question, in a round of the loop `new` is caught in after
/// which the damage was less than before it: the latest such round not repeated yet. If none
/// is left, those of [`least_of_each`].
fn ending_round(f: &FollowupLoop, new: &Performed) -> BTreeMap<u64, usize> {
    let from = new.loop_from.unwrap_or(0);
    let chain: Vec<usize> = f.chain(new.cause).take_while(|i| *i >= from).collect();
    let answers = |(n, i): (usize, &usize)| -> Option<BTreeMap<u64, usize>> {
        let me = &f.begun[*i];
        let before = &chain[n + 1..];
        let same = |j: &usize| f.begun[*j].about == me.about;
        let last = before.iter().position(same).filter(|_| me.less)?;
        let choices = before[..=last].iter().flat_map(|j| &f.begun[*j].choices);
        Some(choices.map(|c| (c.question, c.picked)).collect())
    };
    let mut rounds = chain.iter().enumerate().filter_map(answers);
    rounds
        .find(|r| !f.repeated.contains(r))
        .or_else(|| least_of_each(f, &chain, new).filter(|r| !f.repeated.contains(r)))
        .unwrap_or_default()
}

/// For each instruction of `chain`, which led to `new`, the answers after which there was the
/// least damage compared with what it was about, at their worst: a round may ask for several
/// choices that only end the loop together, never made in the same one. `None` if they all
/// make as much of it or more.
fn least_of_each(
    f: &FollowupLoop,
    chain: &[usize],
    new: &Performed,
) -> Option<BTreeMap<u64, usize>> {
    // By instruction and answers: the damage after it and the damage it was about.
    let mut worst: BTreeMap<(u64, Vec<(u64, usize)>), (i64, i64)> = BTreeMap::new();
    let mut after = i64::from(new.amount);
    for i in chain {
        let me = &f.begun[*i];
        let before = i64::from(me.amount);
        let answers = me.choices.iter().map(|c| (c.question, c.picked)).collect();
        let w = worst.entry((me.about, answers)).or_insert((after, before));
        if after * w.1 > w.0 * before {
            *w = (after, before);
        }
        after = before;
    }
    // (Of those that make as little of it, the fewest: the largest amount there is can't be
    // seen to double.)
    let mut best: BTreeMap<u64, ((i64, i64), &Vec<(u64, usize)>)> = BTreeMap::new();
    for ((about, answers), w) in &worst {
        let b = best.entry(*about).or_insert((*w, answers));
        if (w.0 * b.0 .1, answers.len()) < (b.0 .0 * w.1, b.1.len()) {
            *b = (*w, answers);
        }
    }
    best.values()
        .any(|((after, before), _)| after < before)
        .then(|| best.into_values().flat_map(|(_, a)| a).copied().collect())
}

/// If `new` is caught in a loop, the instructions of its last round, the latest first: from
/// the last one that began in the same state (or, in a chain that reached [`LIMIT`] or is
/// [`LARGE`], was the same but for the amount).
fn last_round(f: &FollowupLoop, new: &mut Performed) -> Option<Vec<usize>> {
    let mut chain: Vec<usize> = f.chain(new.cause).collect();
    let state = |i: &usize| f.begun[*i].state == new.state;
    let about = |i: &usize| f.begun[*i].about == new.about;
    let (last, first) = if let Some(last) = chain.iter().position(state) {
        (last, chain.iter().rposition(state))
    } else if new.length >= LIMIT || grew_large(f, new, &chain) {
        new.length = new.length.max(LIMIT);
        let last = chain.iter().position(about);
        (
            last.unwrap_or(chain.len() - 1),
            chain.iter().rposition(about),
        )
    } else {
        return None;
    };
    // (A loop inside a wider one that started earlier: the choices made since the wider one
    // began are open, too.)
    let first = chain[first.unwrap_or(chain.len() - 1)];
    new.loop_from = Some(new.loop_from.map_or(first, |f| f.min(first)));
    chain.truncate(last + 1);
    Some(chain)
}

/// Whether the chain `chain` led to `new`, about a [`LARGE`] amount, by growing each time it
/// came around: the instruction is one of the chain's, with more damage. One a player just
/// chose differently in gets [`MORE_LARGE`] more to end.
fn grew_large(f: &FollowupLoop, new: &Performed, chain: &[usize]) -> bool {
    let smaller = |i: &usize| f.begun[*i].about == new.about && f.begun[*i].amount < new.amount;
    new.amount >= LARGE && new.length < LIMIT - MORE_LARGE && chain.iter().any(smaller)
}

/// Who must choose differently before the loop `new` begins another round of, after `round`,
/// comes around again (CR 733.3): the active player, or the first player in turn order who
/// can.
fn next_breaker(g: &mut Game, round: &[usize], new: &Performed) -> Option<Breaker> {
    let f = &g.end.followups;
    if f.stops >= MOST_STOPS {
        return None;
    }
    let next = round.iter().rev().flat_map(|i| &f.begun[*i].choices).next();
    let next = next.map(|c| c.question);
    let asked = f.asked(new, next);
    let player = g
        .apnap()
        .into_iter()
        .find(|p| can_differ(&asked, *p, next, &BTreeSet::new()))?;
    let f = &mut g.end.followups;
    f.stops += 1;
    Some(Breaker {
        player,
        from: f.begun.len(),
    })
}

/// Whether the player `p` comes to a question, from `next` on and without one of `past`
/// coming up again, to which they can give a new answer: by the answers they gave before
/// and the other players' latest ones.
fn can_differ(
    asked: &BTreeMap<u64, Asked>,
    p: PlayerId,
    next: Option<u64>,
    past: &BTreeSet<u64>,
) -> bool {
    let mut seen = past.clone();
    let mut todo: Vec<u64> = next.into_iter().collect();
    while let Some(q) = todo.pop() {
        let Some(a) = asked.get(&q).filter(|_| seen.insert(q)) else {
            continue;
        };
        if a.player != p {
            todo.extend(a.given[&a.latest]);
        } else if a.given.len() < a.answers {
            return true;
        } else {
            todo.extend(a.given.values().flatten());
        }
    }
    false
}

impl FollowupLoop {
    /// The instruction `from`, the one that caused it, and so on.
    fn chain(&self, from: Option<usize>) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(from, |i| self.begun[*i].cause)
    }

    /// The questions asked on the way to `at`, and while it was performed, since its loop
    /// began; `next` comes up now.
    fn asked(&self, at: &Performed, next: Option<u64>) -> BTreeMap<u64, Asked> {
        let from = at.loop_from.unwrap_or(usize::MAX);
        let mut way: Vec<&Performed> = self
            .chain(at.cause)
            .take_while(|i| *i >= from)
            .map(|i| &self.begun[i])
            .collect();
        way.reverse();
        way.push(at);
        let choices: Vec<&Choice> = way.into_iter().flat_map(|p| &p.choices).collect();
        let mut out: BTreeMap<u64, Asked> = BTreeMap::new();
        for (i, c) in choices.iter().enumerate() {
            let a = out.entry(c.question).or_insert_with(|| Asked {
                player: c.player,
                answers: c.answers,
                given: BTreeMap::new(),
                latest: c.picked,
            });
            a.latest = c.picked;
            let next = choices.get(i + 1).map(|n| n.question).or(next);
            a.given.insert(c.picked, next);
        }
        out
    }
}

/// The game state, with what the state at priority doesn't tell apart: the instruction and
/// what it knows (the damage prevented, its source), what's left of the replacement and
/// prevention effects, those that can't apply to what it does (CR 614.5), the abilities that
/// have triggered and wait for the resolution to be over, and the random numbers used (a
/// round that flips a coin may end differently).
fn state_of(g: &Game, e: &Effect, ctx: &Ctx, triggered: usize) -> u64 {
    let mut h = DefaultHasher::new();
    g.loop_fingerprint().hash(&mut h);
    (g.pending_triggers.len(), triggered).hash(&mut h);
    g.rng.get_word_pos().hash(&mut h);
    crate::ability::without_ability_uids(|| {
        format!(
            "{e:?}|{ctx:?}|{:?}|{:?}",
            g.replacements,
            g.repl_context.last()
        )
        .hash(&mut h);
    });
    h.finish()
}

/// How many abilities trigger on the events since the `from`th of those not checked for
/// triggers yet (`Game::flush_events` checks them once the resolution is over), as far as
/// their trigger events go: "Whenever damage that would be dealt to you is prevented"
/// (Selfless Squire, CR 615.13) may trigger once more each time around. Not those that
/// trigger only once each turn.
fn triggered_since(g: &Game, from: usize) -> usize {
    let events = g.events.get(from..).unwrap_or_default();
    let times = |t: &TriggerCond, ctx: &Ctx| -> usize {
        let t = match t {
            TriggerCond::FirstTimeEachTurn(_) => return 0,
            TriggerCond::Batched { trigger, .. } => trigger,
            t => t,
        };
        let matches = |ev| g.trigger_matches_ctx(t, ctx, ev).len();
        events.iter().map(matches).sum()
    };
    let mut n = 0;
    for (source, controller, a) in g.current_trigger_sources() {
        if let AbilityKind::Triggered(t) = &a.kind {
            if !t.once_per_turn && t.limit.is_none() {
                let mut ctx = Ctx::new(Some(source), controller);
                ctx.link = a.link;
                ctx.ability_uid = a.uid;
                n += times(&t.trigger, &ctx);
            }
        }
    }
    for d in g.delayed_triggers.iter().filter(|d| !d.once) {
        let mut ctx = d.ctx.clone();
        ctx.source = d.source;
        ctx.controller = d.performer.unwrap_or(d.controller);
        n += times(&d.trigger, &ctx);
    }
    n
}

/// See [`Performed::about`].
fn about(e: &Effect, ctx: &Ctx) -> u64 {
    let event = ctx.event.clone().map(|mut i| {
        i.amount = 0;
        i
    });
    let mut h = DefaultHasher::new();
    crate::ability::without_ability_uids(|| {
        format!("{e:?}|{:?}|{:?}|{event:?}", ctx.source, ctx.controller).hash(&mut h);
    });
    h.finish()
}

/// See [`Left`].
fn what_is_left(g: &Game) -> Left {
    g.replacements
        .iter()
        .filter(|r| r.remaining.is_some() || r.uses.is_some())
        .map(|r| (r.id, r.remaining, r.uses))
        .collect()
}

/// Whether `now` is less than `before`: a chain that uses up a prevention effect a little
/// each time around ends on its own.
fn used_up(before: &Left, now: &Left) -> bool {
    now != before && now.iter().all(|n| before.iter().any(|b| b.0 == n.0))
}

/// What [`Choice::question`] is for `question`, asked of `p` now. `None` outside the
/// instructions [`run`] performs.
fn question_now(g: &Game, p: PlayerId, question: impl Hash) -> Option<u64> {
    let f = &g.end.followups;
    let me = f.begun.get(f.current?)?;
    // The same question can come up several times in one instruction (damage dealt to
    // several players at the same time).
    (0..=me.choices.len())
        .map(|nth| {
            let mut h = DefaultHasher::new();
            (me.about, p, &question, nth).hash(&mut h);
            h.finish()
        })
        .find(|q| me.choices.iter().all(|c| c.question != *q))
}

/// The answers to `question`, of `answers` possible ones, that the player `p` can give now
/// that they must choose differently before a loop comes around again (CR 733.3): new ones,
/// and those that lead to a question they can give a new answer to. `None` if all are open.
pub(crate) fn open_answers(
    g: &mut Game,
    p: PlayerId,
    question: impl Hash,
    answers: usize,
) -> Option<Vec<usize>> {
    if !g.end.followups.repeat.is_empty() {
        let q = question_now(g, p, &question)?;
        if let Some(a) = g.end.followups.repeat.get(&q) {
            return Some(vec![*a]);
        }
    }
    let from = g.end.followups.breaker.filter(|b| b.player == p)?.from;
    let question = question_now(g, p, question)?;
    let f = &g.end.followups;
    let me = f.current?;
    let asked = f.asked(&f.begun[me], Some(question));
    let given = &asked.get(&question)?.given;
    let mut past: BTreeSet<u64> = f
        .chain(Some(me))
        .take_while(|i| *i >= from)
        .flat_map(|i| &f.begun[i].choices)
        .map(|c| c.question)
        .collect();
    past.insert(question);
    let open: Vec<usize> = (0..answers)
        .filter(|a| match given.get(a) {
            None => true,
            Some(next) => can_differ(&asked, p, *next, &past),
        })
        .collect();
    if open.is_empty() || open.len() == answers {
        return None;
    }
    g.log(|_| format!("{p} must choose differently to end a loop"));
    Some(open)
}

/// The player `p` gave the answer `picked` to `question`.
pub(crate) fn chose(g: &mut Game, p: PlayerId, question: impl Hash, answers: usize, picked: usize) {
    let Some(question) = question_now(g, p, question) else {
        return;
    };
    let f = &mut g.end.followups;
    let Some(me) = f.current else {
        return;
    };
    if f.breaker.is_some_and(|b| b.player == p) {
        let asked = f.asked(&f.begun[me], Some(question));
        let given = asked.get(&question).map(|a| &a.given);
        if !given.is_some_and(|v| v.contains_key(&picked)) {
            // They chose differently.
            f.breaker = None;
            let me = &mut f.begun[me];
            let more = if me.amount >= LARGE { MORE_LARGE } else { MORE };
            me.length = me.length.min(LIMIT - more);
        }
    }
    f.begun[me].choices.push(Choice {
        player: p,
        question,
        answers,
        picked,
    });
}
