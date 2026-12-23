//! Mana abilities a reversal keeps (CR 734.1).
//!
//! "Each player may also reverse any legal mana abilities that player activated while making
//! the illegal play, unless mana from those abilities or from any triggered mana abilities
//! they caused to trigger was spent on another mana ability that wasn't reversed. Players
//! may not reverse actions that moved cards to a library, moved cards from a library to any
//! zone other than the stack, caused a library to be shuffled, or caused cards from a library
//! to be revealed." A mana ability that did one of those things, through its cost, its effect
//! or a triggered mana ability it caused to trigger, isn't reversed at all: its cost stays
//! paid, its mana stays in the pool, and abilities trigger on what it did (the register entry
//! `reversal-undoes-mana-abilities`). Neither are the mana abilities whose mana paid for it,
//! nor those that made an object it used.
//!
//! The engine reverses an action by restoring a copy of the game taken before it
//! ([`Game::roll_back`]), so what's kept is performed again on the restored game: each mana
//! ability activated this turn is logged with the decisions made for it and the mana it added
//! and cost ([`begin`], [`finish`]), and [`perform_again`] activates it again with the same
//! decisions, for the same mana. `reversal` checks that it did what it did the first time.

use crate::decision::Answer;
use crate::events::Event;
use crate::game::Game;
use crate::mana::{MadeIn, Mana, ManaType};
use crate::object::Zone;
use crate::types::*;
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;

/// One mana ability that was activated and resolved.
#[derive(Clone, Debug)]
pub struct ManaActivation {
    /// Its number: each activation of a mana ability has its own ([`MadeIn`]).
    pub id: u32,
    pub player: PlayerId,
    pub source: ObjectId,
    pub ability: u64,
    /// The events of the turn it made: the positions of the first, and of the one after the
    /// last ([`position`]).
    pub from: usize,
    pub to: usize,
    hint: Option<Vec<ManaType>>,
    keep: Vec<ObjectId>,
    reserve: Option<ObjectId>,
    rng: Box<(ChaCha8Rng, Vec<ChaCha8Rng>)>,
    /// The decisions made for it (not those made for mana abilities activated to pay for it,
    /// which have their own).
    answers: Vec<(PlayerId, Answer)>,
    /// The order each shuffle it caused gave the library.
    shuffles: Vec<Vec<ObjectId>>,
    /// The mana each instruction that adds mana added while it was activated and resolved
    /// (its own and those of the triggered mana abilities it caused to trigger).
    added: Vec<Vec<Mana>>,
    /// The mana spent on it.
    spent: Vec<Mana>,
}

/// The mana abilities activated this turn (for reversals), those being activated now
/// (innermost last), and what one performed again is given.
#[derive(Clone, Debug, Default)]
pub struct ActivationLog {
    turn: u32,
    /// How many mana abilities players have begun to activate this game.
    count: u32,
    done: Vec<Arc<ManaActivation>>,
    open: Vec<ManaActivation>,
    again: Option<Again>,
}

/// The decisions made for the activation being performed again, how it shuffled libraries and
/// the mana it added, in terms of the objects the restored game had before it.
#[derive(Clone, Debug, Default)]
struct Again {
    answers: VecDeque<(PlayerId, Answer)>,
    shuffles: VecDeque<Vec<ObjectId>>,
    added: VecDeque<Vec<Mana>>,
}

impl ActivationLog {
    /// How many mana abilities players have begun to activate this game: the number of the
    /// last one ([`MadeIn`]).
    pub fn activated(&self) -> u32 {
        self.count
    }
}

/// An object the restored game doesn't have.
const NO_OBJECT: ObjectId = ObjectId(u32::MAX);

/// How many events there have been this turn (batch boundaries aren't counted: checking
/// events for triggers doesn't record them).
pub fn position(g: &Game) -> usize {
    g.turn_events.len() + g.events.iter().filter(|e| waiting(e)).count()
}

/// The events of this turn from the position `from` on ([`position`]).
pub fn events_from(g: &Game, from: usize) -> Vec<Event> {
    let recorded = g.turn_events.iter();
    let all = recorded.chain(g.events.iter().filter(|e| waiting(e)));
    all.skip(from).cloned().collect()
}

fn waiting(e: &Event) -> bool {
    !matches!(e, Event::BatchBoundary)
}

/// `p` begins to activate a mana ability of `source`.
pub fn begin(g: &mut Game, p: PlayerId, source: ObjectId, ability: u64) {
    let turn = g.turn.number;
    let log = &mut g.reversals.log;
    if log.turn != turn {
        log.turn = turn;
        log.done.clear();
        log.open.clear();
    }
    log.count += 1;
    let id = log.count;
    let from = position(g);
    let act = ManaActivation {
        id,
        player: p,
        source,
        ability,
        from,
        to: from,
        hint: g.mana_hint.clone(),
        keep: g.mana_keep.clone(),
        reserve: g.mana_reserve,
        rng: Box::new((g.rng.clone(), g.player_rngs.clone())),
        answers: Vec::new(),
        shuffles: Vec::new(),
        added: Vec::new(),
        spent: Vec::new(),
    };
    g.reversals.log.open.push(act);
}

/// The mana ability activated last has resolved.
pub fn finish(g: &mut Game) {
    let to = position(g);
    if let Some(mut act) = g.reversals.log.open.pop() {
        act.to = to;
        g.reversals.log.done.push(Arc::new(act));
    }
}

/// The mana an instruction adds to a pool, which would be `units`: noted for the mana ability
/// being activated, if one is. One performed again adds the mana it added the first time: it
/// isn't reversed, so its mana stays, whatever it would make now (Gaea's Cradle, once the
/// creatures other mana abilities sacrificed are back).
pub fn mana_added(g: &mut Game, mut units: Vec<Mana>) -> Vec<Mana> {
    let activation = g.player_control.current_activation;
    let log = &mut g.reversals.log;
    let Some(act) = log.open.last_mut() else {
        return units;
    };
    if let Some(first) = log.again.as_mut().and_then(|a| a.added.pop_front()) {
        units = first;
        for m in &mut units {
            m.activation = activation;
        }
    }
    for m in &mut units {
        m.made_in = MadeIn(act.id);
    }
    act.added.push(units.clone());
    units
}

/// `m` was spent (on the mana ability being activated, if one is).
pub fn mana_spent(g: &mut Game, m: &Mana) {
    if let Some(act) = g.reversals.log.open.last_mut() {
        act.spent.push(m.clone());
    }
}

/// `p` made a decision.
pub fn decided(g: &mut Game, p: PlayerId, answer: &Answer) {
    if let Some(act) = g.reversals.log.open.last_mut() {
        act.answers.push((p, answer.clone()));
    }
}

/// The mana the mana abilities activated since `before` (a copy of the game taken earlier this
/// turn) left unspent, with that in the players' pools then.
pub fn unspent_since(before: &Game, g: &Game) -> Vec<Mana> {
    let mut left: Vec<Mana> = Vec::new();
    for p in &before.players {
        left.extend(p.mana_pool.mana.iter().cloned());
    }
    let then = before.reversals.log.count;
    for act in g.reversals.log.done.iter().filter(|a| a.id > then) {
        left.extend(act.added.iter().flatten().cloned());
        for m in &act.spent {
            let same =
                |x: &Mana| x.made_in.0 == m.made_in.0 && x.ty == m.ty && x.source == m.source;
            if let Some(i) = left.iter().position(same) {
                left.remove(i);
            }
        }
    }
    left
}

/// The answer `p` gave when the mana ability being performed again was first activated
/// (`None`: nothing is being performed again), naming the objects as they are now.
pub fn decided_before(g: &mut Game, p: PlayerId) -> Option<Answer> {
    let again = g.reversals.log.again.as_mut()?;
    let same = again.answers.front().is_some_and(|(q, _)| *q == p);
    let answer = again.answers.pop_front().filter(|_| same);
    Some(answer.map_or(Answer::Default, |(_, a)| {
        a.with_objects(|o| if o == NO_OBJECT { o } else { g.current(o) })
    }))
}

/// `p`'s library was put in a random order. For a mana ability performed again, that's the
/// order it was shuffled into the first time.
pub fn shuffled(g: &mut Game, p: PlayerId) {
    if let Some(again) = g.reversals.log.again.as_mut() {
        if let Some(order) = again.shuffles.pop_front() {
            let order: Vec<ObjectId> = order.iter().map(|o| g.current(*o)).collect();
            let library = &mut g.players[p.idx()].library;
            let known = |o: &ObjectId| order.contains(o) && library.contains(o);
            let mut in_order: VecDeque<ObjectId> = order.iter().copied().filter(known).collect();
            let places: Vec<bool> = library.iter().map(known).collect();
            for (o, moves) in library.iter_mut().zip(places) {
                if moves {
                    *o = in_order.pop_front().unwrap_or(*o);
                }
            }
        }
    }
    let order = g.player(p).library.clone();
    if let Some(act) = g.reversals.log.open.last_mut() {
        act.shuffles.push(order);
    }
}

/// Whether `e` is an action CR 734.1 says can't be reversed.
pub(crate) fn is_library_action(attempted: &Game, e: &Event) -> bool {
    match e {
        Event::ZoneChange { from, to, .. } => crate::reversal::is_library_move(*from, *to),
        Event::Shuffled { .. } | Event::ShuffledByAnother { .. } => true,
        Event::Custom {
            name, obj: Some(o), ..
        } => {
            name == crate::reveal::REVEALED
                && matches!(
                    attempted.try_obj(*o).map(|x| x.zone),
                    Some(Zone::Library(_))
                )
        }
        _ => false,
    }
}

/// The mana abilities of the attempt that a reversal keeps, in the order they resolved, and
/// those with all the others activated before the last of them. `events` are the attempt's,
/// the first of them at position `start`; `known` is how many objects the game had before it.
pub fn kept(
    before: &Game,
    attempted: &Game,
    events: &[Event],
    start: usize,
    known: usize,
) -> (Vec<Arc<ManaActivation>>, Vec<Arc<ManaActivation>>) {
    let log = &attempted.reversals.log;
    if log.turn != attempted.turn.number {
        return Default::default();
    }
    let old = &before.reversals.log;
    let skip = if old.turn == log.turn {
        old.done.len()
    } else {
        0
    };
    let acts = log.done.get(skip..).unwrap_or_default();
    let span = |a: &ManaActivation| a.span(start, events.len());
    // Those that did it themselves, not through one activated to pay for them.
    let mut keep: BTreeSet<usize> = (0..acts.len())
        .filter(|&i| {
            acts[i]
                .own_events(&acts[..i], start, events.len())
                .any(|k| is_library_action(attempted, &events[k]))
        })
        .collect();
    let mut todo: Vec<usize> = keep.iter().copied().collect();
    while let Some(i) = todo.pop() {
        let a = &acts[i];
        // Those that made the mana spent on it.
        let paid = |x: &ManaActivation| a.spent.iter().any(|m| m.made_in.0 == x.id);
        let mut needed: Vec<usize> = (0..i).filter(|j| paid(&acts[*j])).collect();
        // What it used that another made ("until" exiles return a permanent as another is
        // sacrificed for mana): its source, what its cost took, what was chosen for it.
        let mut used: Vec<ObjectId> = vec![a.source];
        used.extend(a.answers.iter().flat_map(|(_, x)| x.objects()));
        used.extend(events[span(a)].iter().filter_map(|e| match e {
            Event::ZoneChange { old, .. } => Some(*old),
            _ => None,
        }));
        for o in used.into_iter().filter(|o| o.0 as usize >= known) {
            needed.extend((0..i).find(|j| {
                !acts[*j].within(a)
                    && events[span(&acts[*j])]
                        .iter()
                        .any(|e| matches!(e, Event::ZoneChange { new, .. } if *new == o))
            }));
        }
        for j in needed {
            if keep.insert(j) {
                todo.push(j);
            }
        }
    }
    let up_to = keep.last().map_or(0, |last| last + 1);
    let kept = keep.into_iter().map(|i| acts[i].clone()).collect();
    (kept, acts[..up_to].to_vec())
}

impl ManaActivation {
    /// Whether it was activated to pay for `outer` (or for one activated to pay for it).
    pub fn within(&self, outer: &ManaActivation) -> bool {
        self.id > outer.id && self.from >= outer.from && self.to <= outer.to
    }

    /// Its events among the attempt's `n`, the first of which is at position `start`.
    pub fn span(&self, start: usize, n: usize) -> std::ops::Range<usize> {
        let at = |p: usize| p.saturating_sub(start).min(n);
        at(self.from)..at(self.to)
    }

    /// Those of its events that aren't of one of `others` activated to pay for it.
    pub fn own_events<'a>(
        &'a self,
        others: &'a [Arc<ManaActivation>],
        start: usize,
        n: usize,
    ) -> impl Iterator<Item = usize> + 'a {
        let inner: Vec<_> = others
            .iter()
            .filter(|b| b.within(self))
            .map(|b| b.span(start, n))
            .collect();
        self.span(start, n)
            .filter(move |k| !inner.iter().any(|s| s.contains(k)))
    }
}

/// What [`perform_again`] needs to know of the attempt.
pub struct InAttempt<'a> {
    /// The restored game's object for the attempt's.
    pub object: &'a dyn Fn(&Game, ObjectId) -> Option<ObjectId>,
    /// The number the activation the attempt's mana was made in has in the restored game
    /// (`None`: it isn't performed again, so its mana isn't there).
    pub activation: &'a dyn Fn(u32) -> Option<u32>,
    /// What had left the battlefield by then in the attempt and is back now.
    pub gone: &'a [ObjectId],
    /// The cards that were on the stack.
    pub cast: &'a [ObjectId],
}

/// Performs `act` again on the restored game `g`, with the decisions made the first time and
/// for the same mana. Returns its number in the restored game if it could be activated, and
/// without activating another mana ability to pay for it (if not, `g` is as it was).
pub fn perform_again(g: &mut Game, act: &ManaActivation, was: &InAttempt) -> Option<u32> {
    let source = (was.object)(g, act.source).filter(|s| g.is_live(*s))?;
    let before = g.clone();
    let object = |o: ObjectId| (was.object)(&before, o);
    let objects =
        |v: &[ObjectId]| -> Vec<ObjectId> { v.iter().filter_map(|o| object(*o)).collect() };
    let aside: Vec<SetAside> = was.cast.iter().filter_map(|c| set_aside(g, *c)).collect();
    g.reversals.log.again = Some(Again {
        answers: act
            .answers
            .iter()
            .map(|(p, a)| (*p, a.with_objects(|o| object(o).unwrap_or(NO_OBJECT))))
            .collect(),
        shuffles: act.shuffles.iter().map(|v| objects(v)).collect(),
        added: act
            .added
            .iter()
            .map(|units| {
                let mut units = units.clone();
                for m in &mut units {
                    m.source = m.source.and_then(object);
                }
                units
            })
            .collect(),
    });
    let hint = std::mem::replace(&mut g.mana_hint, Some(act.hint.clone().unwrap_or_default()));
    let mut kept = objects(&act.keep);
    kept.extend_from_slice(was.gone);
    let keep = std::mem::replace(&mut g.mana_keep, kept);
    let reserve = std::mem::replace(&mut g.mana_reserve, act.reserve.and_then(object));
    (g.rng, g.player_rngs) = (*act.rng).clone();
    // Only the mana spent on it is in the pool, and no other mana ability is activated, so that
    // it's what's spent on it again (which also settles the halves of its hybrid symbols).
    let pool_only = g.special.pool_only.replace(act.player);
    let pool = &mut g.players[act.player.idx()].mana_pool.mana;
    let mut others = std::mem::take(pool);
    for m in &act.spent {
        let (made_in, source) = ((was.activation)(m.made_in.0), m.source.and_then(object));
        let same = |x: &Mana| Some(x.made_in.0) == made_in && x.ty == m.ty;
        let i = others
            .iter()
            .position(|x| same(x) && x.source == source && x.snow == m.snow)
            .or_else(|| others.iter().position(same));
        pool.extend(i.map(|i| others.remove(i)));
    }
    let count = g.reversals.log.count;
    let done = g.activate_ability(act.player, source, act.ability).is_ok()
        && g.reversals.log.count == count + 1;
    if !done {
        let feed = g.event_feed.len();
        *g = before;
        g.event_feed.skip_to(feed);
        g.tell_rolled_back();
        return None;
    }
    g.reversals.log.again = None;
    g.mana_hint = hint;
    g.mana_keep = keep;
    g.mana_reserve = reserve;
    g.special.pool_only = pool_only;
    let pool = &mut g.players[act.player.idx()].mana_pool.mana;
    pool.splice(0..0, others);
    g.dirty = true;
    for a in aside.into_iter().rev() {
        put_back(g, a);
    }
    g.reversals.log.done.last().map(|a| a.id)
}

/// A card that was on the stack while a mana ability was activated, out of the zone the
/// reversal returned it to while that ability is performed again: it couldn't be drawn,
/// discarded or shuffled away there.
struct SetAside {
    card: ObjectId,
    zone: Zone,
    /// Its place in the zone's list: in a library counted from the top (the list's end).
    place: usize,
}

fn zone_list(g: &mut Game, zone: Zone) -> Option<&mut Vec<ObjectId>> {
    Some(match zone {
        Zone::Library(p) => &mut g.players[p.idx()].library,
        Zone::Hand(p) => &mut g.players[p.idx()].hand,
        Zone::Graveyard(p) => &mut g.players[p.idx()].graveyard,
        Zone::Exile => &mut g.exile,
        Zone::Command => &mut g.command,
        _ => return None,
    })
}

fn set_aside(g: &mut Game, card: ObjectId) -> Option<SetAside> {
    let zone = g.try_obj(card)?.zone;
    let list = zone_list(g, zone)?;
    let i = list.iter().position(|o| *o == card)?;
    let place = match zone {
        Zone::Library(_) => list.len() - 1 - i,
        _ => i,
    };
    list.remove(i);
    g.obj_mut(card).zone = Zone::Nowhere;
    Some(SetAside { card, zone, place })
}

fn put_back(g: &mut Game, a: SetAside) {
    if let Some(list) = zone_list(g, a.zone) {
        let at = match a.zone {
            Zone::Library(_) => list.len().saturating_sub(a.place),
            _ => a.place.min(list.len()),
        };
        list.insert(at, a.card);
        g.obj_mut(a.card).zone = a.zone;
    }
}
