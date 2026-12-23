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
//! ability activated this turn is logged with the decisions made for it ([`begin`],
//! [`finish`]), and [`perform_again`] activates it again with the same decisions.

use crate::decision::Answer;
use crate::events::Event;
use crate::game::Game;
use crate::mana::ManaType;
use crate::object::Zone;
use crate::types::*;
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::Arc;

/// One mana ability that was activated and resolved.
#[derive(Clone, Debug)]
pub struct ManaActivation {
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
    /// The sources of the mana added while it was activated and resolved, and of the mana
    /// spent on it.
    added: Vec<ObjectId>,
    spent: Vec<ObjectId>,
}

/// The mana abilities activated this turn (for reversals), those being activated now
/// (innermost last), and what one performed again is given.
#[derive(Clone, Debug, Default)]
pub struct ActivationLog {
    turn: u32,
    done: Vec<Arc<ManaActivation>>,
    open: Vec<ManaActivation>,
    again: Option<Again>,
}

/// The decisions and shuffles of the activation being performed again, as objects of the
/// restored game.
#[derive(Clone, Debug, Default)]
struct Again {
    answers: VecDeque<(PlayerId, Answer)>,
    shuffles: VecDeque<Vec<ObjectId>>,
}

/// How many events there have been this turn (batch boundaries aren't counted: checking
/// events for triggers doesn't record them).
pub fn position(g: &Game) -> usize {
    let waiting = |e: &&Event| !matches!(e, Event::BatchBoundary);
    g.turn_events.len() + g.events.iter().filter(waiting).count()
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
    let from = position(g);
    let act = ManaActivation {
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

/// Mana from `source` was added to a pool.
pub fn mana_added(g: &mut Game, source: Option<ObjectId>) {
    if let (Some(act), Some(s)) = (g.reversals.log.open.last_mut(), source) {
        act.added.push(s);
    }
}

/// Mana from `sources` was spent (on the mana ability being activated, if one is).
pub fn mana_spent(g: &mut Game, sources: &[ObjectId]) {
    if let Some(act) = g.reversals.log.open.last_mut() {
        act.spent.extend_from_slice(sources);
    }
}

/// `p` made a decision.
pub fn decided(g: &mut Game, p: PlayerId, answer: &Answer) {
    if let Some(act) = g.reversals.log.open.last_mut() {
        act.answers.push((p, answer.clone()));
    }
}

/// The answer `p` gave when the mana ability being performed again was first activated
/// (`None`: nothing is being performed again).
pub fn decided_before(g: &mut Game, p: PlayerId) -> Option<Answer> {
    let again = g.reversals.log.again.as_mut()?;
    let same = again.answers.front().is_some_and(|(q, _)| *q == p);
    Some(if same {
        again.answers.pop_front().map_or(Answer::Default, |a| a.1)
    } else {
        Answer::Default
    })
}

/// `p`'s library was put in a random order. For a mana ability performed again, that's the
/// order it was shuffled into the first time.
pub fn shuffled(g: &mut Game, p: PlayerId) {
    if let Some(again) = g.reversals.log.again.as_mut() {
        if let Some(order) = again.shuffles.pop_front() {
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
fn is_library_action(attempted: &Game, e: &Event) -> bool {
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

/// The mana abilities of the attempt that a reversal keeps, in the order they resolved.
/// `events` are the attempt's, the first of them at position `start`; `known` is how many
/// objects the game had before it.
pub fn kept(
    before: &Game,
    attempted: &Game,
    events: &[Event],
    start: usize,
    known: usize,
) -> Vec<Arc<ManaActivation>> {
    let log = &attempted.reversals.log;
    if log.turn != attempted.turn.number {
        return Vec::new();
    }
    let old = &before.reversals.log;
    let skip = if old.turn == log.turn {
        old.done.len()
    } else {
        0
    };
    let acts: Vec<Arc<ManaActivation>> = log.done.get(skip..).unwrap_or_default().to_vec();
    let span = |a: &ManaActivation| {
        let at = |p: usize| p.saturating_sub(start).min(events.len());
        at(a.from)..at(a.to)
    };
    let inside = |a: &ManaActivation, b: &ManaActivation| a.from >= b.from && a.to <= b.to;
    // Those that did it themselves, not through one activated to pay for them.
    let mut keep: BTreeSet<usize> = (0..acts.len())
        .filter(|&i| {
            span(&acts[i]).any(|k| {
                is_library_action(attempted, &events[k])
                    && !(0..i).any(|j| inside(&acts[j], &acts[i]) && span(&acts[j]).contains(&k))
            })
        })
        .collect();
    let mut todo: Vec<usize> = keep.iter().copied().collect();
    while let Some(i) = todo.pop() {
        let a = &acts[i];
        let mut needed: Vec<usize> = Vec::new();
        // The latest before it that added mana from each source whose mana was spent on it.
        for s in &a.spent {
            needed.extend((0..i).rev().find(|j| acts[*j].added.contains(s)));
        }
        // What it used that another made ("until" exiles return a permanent as another is
        // sacrificed for mana).
        let mut used: Vec<ObjectId> = vec![a.source];
        used.extend(events[span(a)].iter().filter_map(|e| match e {
            Event::ZoneChange { old, .. } => Some(*old),
            _ => None,
        }));
        for o in used.into_iter().filter(|o| o.0 as usize >= known) {
            needed.extend((0..i).find(|j| {
                !inside(&acts[*j], a)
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
    keep.into_iter().map(|i| acts[i].clone()).collect()
}

/// Performs `act` again on the restored game `g`, with the decisions made the first time;
/// `map` gives the restored game's object for the attempt's, `gone` what had left the
/// battlefield or its zone by then in the attempt and is back now, and `cast` the cards
/// that were on the stack. Returns whether it could be activated (if not, `g` is as it was).
pub fn perform_again(
    g: &mut Game,
    act: &ManaActivation,
    map: impl Fn(&Game, ObjectId) -> Option<ObjectId>,
    gone: &[ObjectId],
    cast: &[ObjectId],
) -> bool {
    let Some(source) = map(g, act.source).filter(|s| g.is_live(*s)) else {
        return false;
    };
    let before = g.clone();
    let aside: Vec<SetAside> = cast.iter().filter_map(|c| set_aside(g, *c)).collect();
    let objects =
        |v: &[ObjectId]| -> Vec<ObjectId> { v.iter().filter_map(|o| map(&before, *o)).collect() };
    let to_restored: HashMap<ObjectId, ObjectId> = act
        .answers
        .iter()
        .flat_map(|(_, a)| a.objects())
        .filter_map(|o| Some((o, map(&before, o)?)))
        .collect();
    g.reversals.log.again = Some(Again {
        answers: act
            .answers
            .iter()
            .map(|(p, a)| (*p, a.with_objects(|o| *to_restored.get(&o).unwrap_or(&o))))
            .collect(),
        shuffles: act.shuffles.iter().map(|v| objects(v)).collect(),
    });
    let hint = std::mem::replace(&mut g.mana_hint, Some(act.hint.clone().unwrap_or_default()));
    let mut kept = objects(&act.keep);
    kept.extend_from_slice(gone);
    let keep = std::mem::replace(&mut g.mana_keep, kept);
    let reserve = std::mem::replace(
        &mut g.mana_reserve,
        act.reserve.and_then(|r| map(&before, r)),
    );
    (g.rng, g.player_rngs) = (*act.rng).clone();
    let done = g.activate_ability(act.player, source, act.ability).is_ok();
    if !done {
        let feed = g.event_feed.len();
        *g = before;
        g.event_feed.skip_to(feed);
        g.tell_rolled_back();
        return false;
    }
    g.reversals.log.again = None;
    g.mana_hint = hint;
    g.mana_keep = keep;
    g.mana_reserve = reserve;
    for a in aside.into_iter().rev() {
        put_back(g, a);
    }
    true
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
