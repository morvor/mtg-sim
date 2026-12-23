//! Reversing an illegal action (CR 734.1), keeping its library actions.
//!
//! CR 734.1: "If a player takes an illegal action or starts to take an action but can't
//! legally complete it, the entire action is reversed and any payments already made are
//! canceled. No abilities trigger and no effects apply as a result of an undone action.
//! ... Players may not reverse actions that moved cards to a library, moved cards from a
//! library to any zone other than the stack, caused a library to be shuffled, or caused
//! cards from a library to be revealed."
//!
//! The engine reverses an action by restoring a copy of the game taken before it began
//! ([`Game::roll_back`]). [`keep_library_actions`] then performs again, on the restored
//! game and in the order they happened, the library actions the attempt took (the register
//! entry `illegal-action-reversal-restores-libraries`):
//!
//! * a card moved to a library, or from a library to a zone other than the stack, is
//!   moved there again: the card (followed back through the attempt's zone changes, so a
//!   card a payment sacrificed and a replacement effect then shuffled into its library is
//!   the permanent the restored game has) leaves where it is in the restored game and
//!   becomes a new object in that zone (CR 400.7);
//! * a shuffled library is shuffled: each library a kept action touched gets the order it
//!   had when the attempt ended, and the random generators keep the state the shuffles
//!   left them in;
//! * a library card that was revealed is revealed again, so it stays known.
//!
//! A mana ability that did one of them isn't reversed at all: it's activated again, with
//! its cost, its mana and everything else it did ([`crate::kept_mana_abilities`], register
//! entry `reversal-undoes-mana-abilities`).
//!
//! Everything else the attempt did is undone: the payments for the spell or ability, the
//! other mana abilities, life, damage, counters, the other zone changes (a card cast from a
//! library goes back to it, CR 734.1's "other than the stack"). The kept actions are actions
//! that happened: abilities trigger on them as on any other (a draw, a card leaving the
//! battlefield, a mill, a shuffle), but not on the undone part of the event they were part
//! of (a sacrifice for offering that a replacement effect made a library action is a payment,
//! and canceled; the register entry `reversal-kept-library-actions-trigger`).

use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::*;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

/// Bookkeeping about reversals (for the properties and tests; not game state).
#[derive(Clone, Debug, Default)]
pub struct ReversalState {
    /// The library actions kept by reversals so far this game (CR 734.1).
    pub kept: u64,
    /// The mana abilities kept by reversals so far this game (`kept_mana_abilities`).
    pub kept_abilities: u64,
    /// The mana abilities activated this turn.
    pub log: crate::kept_mana_abilities::ActivationLog,
}

/// Whether a zone change is one CR 734.1 says can't be reversed: to a library, or from a
/// library to any zone other than the stack.
pub fn is_library_move(from: Zone, to: Zone) -> bool {
    matches!(to, Zone::Library(_)) || matches!(from, Zone::Library(_)) && to != Zone::Stack
}

/// The events the attempt produced: those recorded this turn since the snapshot was taken,
/// then the ones still waiting to be checked for triggers, without the snapshot's own
/// waiting events (which the restored game still has). Batch boundaries are left out:
/// checking events for triggers doesn't record them this turn, so the snapshot's waiting
/// events are counted without them whether or not the attempt checked them (a cost paid as
/// a spell resolves is attempted with the events of the resolution so far still waiting).
fn attempt_events(snapshot: &Game, attempted: &Game) -> Vec<Event> {
    // An attempt doesn't end the turn or a subgame, nor remove objects: anything else is
    // not a game this snapshot was taken from.
    if attempted.turn.number != snapshot.turn.number
        || attempted.subgames.depth != snapshot.subgames.depth
        || attempted.objects.len() < snapshot.objects.len()
        || attempted.turn_events.len() < snapshot.turn_events.len()
    {
        return vec![];
    }
    let boundary = |e: &&Event| matches!(e, Event::BatchBoundary);
    let mut all: Vec<Event> = attempted.turn_events[snapshot.turn_events.len()..]
        .iter()
        .chain(attempted.events.iter())
        .filter(|e| !boundary(e))
        .cloned()
        .collect();
    let skip = snapshot
        .events
        .iter()
        .filter(|e| !boundary(e))
        .count()
        .min(all.len());
    all.drain(..skip);
    all
}

/// The cause a kept zone change is performed again with: the payment or action it was
/// part of is undone, so a move that was a sacrifice, a discard, a destruction or a cost
/// is only a move now (it doesn't trigger "whenever you sacrifice" or "whenever you
/// discard").
fn kept_cause(c: MoveCause) -> MoveCause {
    match c {
        MoveCause::Sacrifice
        | MoveCause::Discard
        | MoveCause::Destroy
        | MoveCause::Cost
        | MoveCause::Cast
        | MoveCause::PlayLand
        | MoveCause::Counter
        | MoveCause::StateBased => MoveCause::Other,
        other => other,
    }
}

struct Replay<'a> {
    attempted: &'a Game,
    /// The snapshot's object count: objects below it exist in the restored game too.
    known: usize,
    /// Objects the attempt created by a zone change: their previous object.
    previous: HashMap<ObjectId, ObjectId>,
    /// Objects of the attempt created by kept zone changes: the object each became in the
    /// restored game.
    made: HashMap<ObjectId, ObjectId>,
    /// The counters the permanents the attempt put onto the battlefield entered with, and
    /// who put them (CR 122.6a).
    entered_with: HashMap<ObjectId, Vec<(CounterKind, u32, PlayerId)>>,
    /// Libraries a kept action touched.
    libraries: BTreeSet<PlayerId>,
    shuffled: bool,
    kept: u64,
}

impl Replay<'_> {
    /// The restored game's object for the attempt's `id`: the same card (CR 400.7: the
    /// objects it was are followed back through the attempt's zone changes, and through
    /// the new objects it became without changing zones: a revealed card reordered in its
    /// library, CR 701.20d, or a top card revealed again, CR 401.6).
    fn map(&self, g: &Game, mut id: ObjectId) -> Option<ObjectId> {
        loop {
            if let Some(m) = self.made.get(&id) {
                return Some(g.current(*m));
            }
            if (id.0 as usize) < self.known {
                return Some(g.current(id));
            }
            id = match self.previous.get(&id) {
                Some(old) => *old,
                None => self.attempted.try_obj(id)?.prev?,
            };
        }
    }
}

/// After `g` was restored from a snapshot taken before an action that turned out to be
/// illegal, performs again the library actions the attempt (`attempted`, the game as the
/// attempt left it) took, which CR 734.1 says can't be reversed. See the module docs.
pub fn keep_library_actions(g: &mut Game, attempted: &Game) {
    let events = attempt_events(g, attempted);
    if events.is_empty() {
        return;
    }
    let mut r = Replay {
        attempted,
        known: g.objects.len(),
        previous: HashMap::new(),
        made: HashMap::new(),
        entered_with: HashMap::new(),
        libraries: BTreeSet::new(),
        shuffled: false,
        kept: 0,
    };
    for e in &events {
        match e {
            Event::ZoneChange { old, new, .. } => {
                r.previous.insert(*new, *old);
            }
            // (`as_put` is `None` for the counters a permanent entered with.)
            Event::CountersAdded {
                target: Entity::Object(o),
                kind,
                n,
                by: Some(by),
                as_put: None,
                ..
            } => {
                let counters = r.entered_with.entry(*o).or_default();
                counters.push((kind.clone(), *n, *by));
            }
            _ => {}
        }
    }
    let start = crate::kept_mana_abilities::position(g);
    let whole = crate::kept_mana_abilities::kept(g, attempted, &events, start, r.known);
    let mut random = false;
    let mut skip_to = 0;
    // As in the attempt, cards drawn stay hidden, and libraries' new top cards aren't
    // revealed, until all of it is done (CR 121.8, 401.5).
    if !whole.is_empty() {
        g.special.casting += 1;
    }
    for (i, e) in events.iter().enumerate() {
        // The mana abilities kept whole, each as its part of the attempt is reached (those
        // that paid for it first).
        if i < skip_to {
            continue;
        }
        if let Some(outer) = whole
            .iter()
            .filter(|a| a.from - start == i && a.to > a.from)
            .max_by_key(|a| a.to)
        {
            let parts: Vec<_> = whole
                .iter()
                .filter(|a| a.from >= outer.from && a.to <= outer.to)
                .collect();
            let span = i..(outer.to - start).min(events.len());
            if keep_whole(g, &mut r, &parts, &events[..i], &events[span.clone()]) {
                skip_to = span.end;
                random = true;
                continue;
            }
        }
        match e {
            Event::ZoneChange {
                old,
                new,
                from,
                to,
                cause,
                by,
                ..
            } if is_library_move(*from, *to) => move_again(g, &mut r, *old, *new, *to, *cause, *by),
            Event::Shuffled { player } => {
                r.libraries.insert(*player);
                r.shuffled = true;
                r.kept += 1;
                // CR 401.6, 701.20d, 701.23h: what shuffling ends.
                crate::reveal::library_reordered(g, *player);
                crate::zones::library_shuffled(g, *player);
                crate::search_rules::library_shuffled(g, *player);
                g.emit(Event::Shuffled { player: *player });
            }
            Event::ShuffledByAnother { library, by } => {
                r.libraries.insert(*library);
                r.shuffled = true;
                r.kept += 1;
                crate::reveal::library_reordered(g, *library);
                crate::zones::library_shuffled(g, *library);
                crate::search_rules::library_shuffled(g, *library);
                g.emit(Event::ShuffledByAnother {
                    library: *library,
                    by: *by,
                });
            }
            Event::Drew { player, card, .. } => {
                // The draw's move was performed again just before (a draw is a library
                // action, so it's counted as one).
                if let Some(c) = r.made.get(card).map(|c| g.current(*c)) {
                    let nth = {
                        let n = g.history.cards_drawn.entry(*player).or_insert(0);
                        *n += 1;
                        *n
                    };
                    g.emit(Event::Drew {
                        player: *player,
                        card: c,
                        nth,
                    });
                    // "As you draw it" abilities (CR 121.8, 121.9).
                    crate::draw_rules::card_drawn(g, *player, c, nth);
                }
            }
            Event::Milled { player, cards } => {
                let cards: Vec<ObjectId> = cards
                    .iter()
                    .filter_map(|c| r.made.get(c).map(|c| g.current(*c)))
                    .collect();
                if !cards.is_empty() {
                    g.emit(Event::Milled {
                        player: *player,
                        cards,
                    });
                }
            }
            Event::Custom {
                name,
                player: Some(p),
                obj: Some(o),
                ..
            } if name == crate::reveal::REVEALED
                && matches!(
                    attempted.try_obj(*o).map(|x| x.zone),
                    Some(Zone::Library(_))
                ) =>
            {
                if let Some(c) = r.map(g, *o).filter(|c| g.is_live(*c)) {
                    r.kept += 1;
                    crate::reveal::reveal(g, *p, &[c], None);
                }
            }
            _ => {}
        }
    }
    // Each library a kept action touched is in the order the attempt left it in.
    for p in r.libraries.clone() {
        reorder_library(g, &r, p);
    }
    if r.shuffled || random {
        // The randomness the kept shuffles used stays used.
        g.rng = attempted.rng.clone();
        g.player_rngs = attempted.player_rngs.clone();
    }
    if r.kept == 0 {
        // Nothing kept: the restored game is exactly the snapshot.
        if !whole.is_empty() {
            g.special.casting -= 1;
        }
        return;
    }
    g.reversals.kept += r.kept;
    g.recompute();
    if !whole.is_empty() {
        crate::draw_rules::finish_casting(g);
    }
    // CR 401.5: a library's new top card is revealed (unless a spell is still being cast).
    if g.special.casting == 0 {
        crate::zones::update_revealed_tops(g);
    }
}

/// Performs the mana abilities `parts` (one the reversal keeps, after those that paid for it)
/// again on `g`, with the decisions made for them (`kept_mana_abilities`); `made` are the
/// events they made in the attempt, `before` the attempt's events before them. Returns
/// whether that did the library actions they did; if not, `g` is as it was.
fn keep_whole(
    g: &mut Game,
    r: &mut Replay,
    parts: &[&Arc<crate::kept_mana_abilities::ManaActivation>],
    before: &[Event],
    made: &[Event],
) -> bool {
    let restored = g.clone();
    // What was on the stack, being cast, and what had left its zone, in the attempt.
    let mut cast = Vec::new();
    let mut gone = Vec::new();
    for e in before {
        if let Event::ZoneChange { old, to, .. } = e {
            let Some(o) = r.map(g, *old) else {
                continue;
            };
            if *to == Zone::Stack {
                cast.push(o);
            } else if g.obj(o).zone == Zone::Battlefield {
                gone.push(o);
            }
        }
    }
    let undo = |g: &mut Game, restored: Game| {
        let feed = g.event_feed.len();
        *g = restored;
        g.event_feed.skip_to(feed);
        g.tell_rolled_back();
        false
    };
    for a in parts {
        let map = |g: &Game, o: ObjectId| r.map(g, o);
        if !crate::kept_mana_abilities::perform_again(g, a, map, &gone, &cast) {
            return undo(g, restored);
        }
    }
    let mut kept = 0;
    let mut libraries = BTreeSet::new();
    let mut shuffled = false;
    for e in made {
        match e {
            Event::ZoneChange { old, from, to, .. } if is_library_move(*from, *to) => {
                // (A token has no card to follow.)
                if let Some(o) = r.map(&restored, *old) {
                    if g.is_live(o) {
                        return undo(g, restored);
                    }
                }
                kept += 1;
                for z in [from, to] {
                    if let Zone::Library(p) = z {
                        libraries.insert(*p);
                    }
                }
            }
            Event::Shuffled { player: p } | Event::ShuffledByAnother { library: p, .. } => {
                libraries.insert(*p);
                shuffled = true;
                kept += 1;
            }
            Event::Custom {
                name, obj: Some(o), ..
            } if name == crate::reveal::REVEALED
                && matches!(
                    r.attempted.try_obj(*o).map(|x| x.zone),
                    Some(Zone::Library(_))
                ) =>
            {
                kept += 1;
            }
            _ => {}
        }
    }
    r.libraries.extend(libraries);
    r.shuffled |= shuffled;
    r.kept += kept;
    g.reversals.kept_abilities += parts.len() as u64;
    true
}

fn move_again(
    g: &mut Game,
    r: &mut Replay,
    old: ObjectId,
    new: ObjectId,
    to: Zone,
    cause: MoveCause,
    by: Option<PlayerId>,
) {
    let Some(obj) = r.map(g, old) else {
        return;
    };
    if !g.is_live(obj) {
        return;
    }
    let from = g.obj(obj).zone;
    if let Zone::Library(p) = from {
        r.libraries.insert(p);
    }
    if let Zone::Library(p) = to {
        r.libraries.insert(p);
    }
    let after = r.attempted.obj(new);
    let mut etb = EtbInfo::default();
    if to == Zone::Battlefield {
        etb.controller = Some(after.controller);
        etb.tapped = after.tapped;
        // The counters it entered with: the attempt applied every effect on them.
        etb.counters_by = r.entered_with.remove(&new).unwrap_or_default();
        etb.counters_settled = true;
    }
    let lookback = (from == Zone::Battlefield).then(|| Arc::new(g.lookback_snapshot()));
    let face_down = to == Zone::Exile && after.face_down;
    let moved = g.perform_move(
        MoveEv {
            obj,
            to,
            pos: crate::ability::LibraryPosition::Top,
            cause: kept_cause(cause),
            by,
            etb,
            source: None,
        },
        lookback,
    );
    if let Some(n) = moved {
        r.made.insert(new, n);
        r.kept += 1;
        if face_down {
            g.objects[n.0 as usize].face_down = true;
            crate::zones::face_down_exiled(g, vec![(n, None)]);
        }
    }
}

/// Puts `p`'s library in the order the attempt left it in. A card whose leaving the
/// library was undone (one cast from it, which goes back, CR 734.1) keeps its place
/// counted from the top.
fn reorder_library(g: &mut Game, r: &Replay, p: PlayerId) {
    let now = g.players[p.idx()].library.clone();
    let present: BTreeSet<ObjectId> = now.iter().copied().collect();
    let mut order: Vec<ObjectId> = Vec::with_capacity(now.len());
    for id in &r.attempted.players[p.idx()].library {
        if let Some(c) = r.map(g, *id) {
            if present.contains(&c) && !order.contains(&c) {
                order.push(c);
            }
        }
    }
    let placed: BTreeSet<ObjectId> = order.iter().copied().collect();
    for (i, id) in now.iter().enumerate() {
        if placed.contains(id) {
            continue;
        }
        let from_top = now.len() - 1 - i;
        let at = order.len().saturating_sub(from_top);
        order.insert(at, *id);
    }
    g.players[p.idx()].library = order;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The snapshot's waiting events are left out whether or not the attempt checked them
    /// for triggers, batch boundaries (which checking doesn't record) included.
    #[test]
    fn the_snapshots_waiting_events_are_left_out_with_their_batch_boundaries() {
        let t = crate::testing::TestGame::new(2);
        let mut snapshot = t.g.clone();
        let waiting = |p: PlayerId| Event::Shuffled { player: p };
        snapshot.events = vec![
            waiting(PlayerId(1)),
            Event::BatchBoundary,
            waiting(PlayerId(1)),
        ];
        let attempt = waiting(PlayerId(0));
        // Not checked during the attempt: still waiting, the attempt's after them.
        let mut attempted = snapshot.clone();
        attempted.events.push(attempt.clone());
        let got = attempt_events(&snapshot, &attempted);
        assert_eq!(format!("{got:?}"), format!("{:?}", vec![attempt.clone()]));
        // Checked during the attempt: recorded this turn without the boundary.
        let mut attempted = snapshot.clone();
        attempted.events.clear();
        attempted.turn_events.push(waiting(PlayerId(1)));
        attempted.turn_events.push(waiting(PlayerId(1)));
        attempted.turn_events.push(attempt.clone());
        let got = attempt_events(&snapshot, &attempted);
        assert_eq!(format!("{got:?}"), format!("{:?}", vec![attempt]));
    }
}
