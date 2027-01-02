//! Export of the engine's settle loop (state-based actions and putting triggered abilities on
//! the stack, CR 704, 603.3b, 117.5) to the input format of the clean-room reference
//! `crates/mtg-settle-ref` (its README documents the JSON), for the differential harness
//! `mtg-tools settle-diff` (work item nversion-settle-2).
//!
//! The engine doesn't depend on the reference: this module writes plain JSON, which the
//! harness parses into the reference's model.
//!
//! # Recording
//!
//! [`Game::settle`] calls the hooks of this module ([`begin`], [`after_state_triggers_start`],
//! [`loop_top`], [`after_check`], [`after_state_triggers_between`], [`after_state_triggers`],
//! [`after_placement`], [`end`]), and [`Game::momentary_state`] calls [`after_momentary_state`];
//! they do nothing unless a recording is on: a sink installed
//! on the thread ([`set_sink`], used by the harness's random games) or
//! `MTG_SETTLE_SNAPSHOT=<dir>` ([`SNAPSHOT_ENV`], test runs: every settle of a test that did
//! something is written to `<dir>/settle-<pid>.jsonl`, with the test's name). A record is
//! one settle loop:
//!
//! - `steps`: in order, first `{"at": "state_triggers", "start": true, "new": [...]}`, the
//!   state triggers found in the state the loop starts from (CR 603.8; they're among the
//!   first top's waiting abilities); `{"at": "top", "pending": [...], "state": {...}}` each
//!   time the loop is about to check state-based actions (after the events so far were
//!   checked for triggers; `"skip": reason` instead of `state` when the state can't be
//!   expressed in the reference's vocabulary); `{"at": "check", "performed": bool,
//!   "actions": [...]}` after each check (what it did, read from its events and from the
//!   state before it);
//!   `{"at": "state_triggers", "new": [...]}` after a check that performed nothing, and
//!   `{"at": "state_triggers", "between": true, "new": [...]}` after one that performed
//!   something (CR 603.8: the state between two checks); `{"at": "place", "placed":
//!   [...], "second": [...]}` after the waiting triggered abilities were put on the stack
//!   (`placed`: in the order they went on it; `second`: those that triggered on one of them
//!   triggering and went on the stack in the second part of CR 603.3b's process, as
//!   waiting abilities; one that triggered on an ability never put on the stack, CR 800.4d,
//!   was waiting already and is in the steps' `pending` instead, flagged
//!   `on_ability_triggering`);
//! - among those steps, `{"at": "moment", "state": {...}, "new": [...]}` where the engine
//!   looked for state triggers in a state that was about to change again before the loop's
//!   next step (CR 603.8, 610.3: before and after an "until" effect returns something), with
//!   the state it saw and the abilities it found (which that state lists as waiting);
//! - `did`, `result` (the game's end), `priority` and `cleanup` at the end.
//!
//! # Translation
//!
//! Characteristics are the engine's, as computed (power and toughness less the `+1/+1` and
//! `-1/-1` counters, which the reference adds itself). Rules-modifying effects the engine
//! evaluates are given as facts in the reference's vocabulary: a permanent the legend rule
//! doesn't apply to gets "the legend rule doesn't apply to this"; a player who can't lose
//! the game, or doesn't lose it for having 0 or less life, gets an emblem with that ability;
//! an Aura's enchant restriction is "anything" or "nothing" as the engine evaluates it for
//! what it's attached to. Triggered abilities whose trigger event is in the reference's
//! vocabulary (dies, put into a graveyard from the battlefield, leaves the battlefield,
//! sacrificed, a player loses the game, becomes unattached, chapter abilities, state
//! triggers about controlling no permanents of a kind, an empty hand or a life total) are
//! translated, labelled by [`label`]; the others are listed as untranslated, so the harness
//! compares only the triggers both sides know. States the vocabulary can't express (a
//! replacement effect on losing the game, a bestowed Aura, an Aura attached to a card in a
//! graveyard, ...) are skipped with a reason.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::once_each_turn::{self, OnceAction};
use crate::turn::{Stage, Step};
use crate::types::*;
use serde_json::{json, Map, Value as J};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// The environment variable naming the snapshot directory.
pub const SNAPSHOT_ENV: &str = "MTG_SETTLE_SNAPSHOT";

/// Receives each finished record (see the module docs).
pub type Sink = Box<dyn FnMut(J)>;

thread_local! {
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
    static ACTIVE: RefCell<Vec<Rec>> = const { RefCell::new(Vec::new()) };
}

/// Installs (or, with `None`, removes) the record sink of this thread.
pub fn set_sink(sink: Option<Sink>) {
    SINK.with(|s| *s.borrow_mut() = sink);
}

fn has_sink() -> bool {
    SINK.with(|s| s.borrow().is_some())
}

/// One settle loop being recorded.
struct Rec {
    steps: Vec<J>,
    /// What the state looked like before the current check, to read what it did.
    pre: Option<Pre>,
    /// The waiting triggered abilities as the loop last looked (by `order`).
    pending_before: BTreeSet<u64>,
    /// The stack's size before triggered abilities were put on it.
    stack_before: usize,
    /// The abilities that trigger on another ability triggering already waiting before
    /// triggered abilities were put on the stack (source, ability uid): they triggered on
    /// one never put on the stack (CR 800.4d) and were listed as waiting, not as `second`.
    second_waiting: Vec<(ObjectId, u64)>,
    /// Whether anything at all happened (otherwise a test's record isn't written).
    eventful: bool,
    /// The events processed while the current check runs (a check can process events
    /// itself, e.g. as a player loses the game).
    check_events: Option<Vec<crate::events::Event>>,
}

/// Called as events are processed ([`Game::flush_events`]): keeps those of a check being
/// recorded.
pub fn flushed(events: &[crate::events::Event]) {
    ACTIVE.with(|a| {
        if let Ok(mut a) = a.try_borrow_mut() {
            if let Some(r) = a.last_mut() {
                if let Some(v) = r.check_events.as_mut() {
                    v.extend(events.iter().cloned());
                }
            }
        }
    });
}

#[derive(Default)]
struct Pre {
    objects: Vec<(
        ObjectId,
        Zone,
        BTreeMap<CounterKind, u32>,
        Option<Entity>,
        ObjKind,
    )>,
    players: Vec<(bool, bool, Option<u32>)>,
    protectors: Vec<(ObjectId, Option<PlayerId>)>,
    sectors: Vec<(ObjectId, Option<String>)>,
    shields: BTreeMap<ObjectId, u32>,
    /// How many regenerations the turn's history held.
    regenerated: usize,
    /// Bestowed Auras (CR 702.103b).
    bestowed: BTreeSet<ObjectId>,
    /// One-shot loss replacement effects (id, player).
    loss_effects: Vec<(u32, PlayerId)>,
}

/// What [`begin`] started, handed back to [`end`]. Dropped without [`end`] (a panic
/// unwinding through the settle loop, caught further up), it discards its record and any
/// opened after it, so no stale record stays open on the thread to collect the steps of
/// later settles.
pub struct Started(Option<usize>);

impl Drop for Started {
    fn drop(&mut self) {
        if let Some(depth) = self.0.take() {
            let _ = ACTIVE.try_with(|a| {
                if let Ok(mut a) = a.try_borrow_mut() {
                    a.truncate(depth);
                }
            });
        }
    }
}

/// Called as [`Game::settle`] starts: starts a record if recording is on.
pub fn begin(g: &Game) -> Started {
    let on = has_sink() || (snapshot_dir().is_some() && !std::thread::panicking());
    if !on {
        return Started(None);
    }
    let _ = g;
    let depth = ACTIVE.with(|a| {
        let mut a = a.borrow_mut();
        a.push(Rec {
            steps: Vec::new(),
            pre: None,
            pending_before: BTreeSet::new(),
            stack_before: 0,
            second_waiting: Vec::new(),
            eventful: false,
            check_events: None,
        });
        a.len() - 1
    });
    Started(Some(depth))
}

/// Whether a settle loop is being recorded on this thread (none once every settle ended,
/// or unwound).
pub fn is_recording() -> bool {
    recording()
}

fn with_rec(f: impl FnOnce(&mut Rec)) {
    ACTIVE.with(|a| {
        if let Some(r) = a.borrow_mut().last_mut() {
            f(r);
        }
    });
}

fn recording() -> bool {
    ACTIVE.with(|a| !a.borrow().is_empty())
}

/// A step with the game state as it is, or why it isn't exported.
fn state_step(g: &Game, at: &str) -> Map<String, J> {
    let exported = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| export(g)));
    let mut step = Map::new();
    step.insert("at".into(), json!(at));
    step.insert("game_over".into(), json!(g.result.is_some()));
    match exported {
        Ok(Ok(s)) => {
            step.insert("state".into(), s);
        }
        Ok(Err(reason)) => {
            step.insert("skip".into(), json!(reason));
        }
        Err(_) => {
            step.insert("skip".into(), json!("export panicked"));
        }
    }
    step
}

/// Called each time the loop is about to check state-based actions, after the events so far
/// were checked for triggered abilities.
pub fn loop_top(g: &mut Game) {
    if !recording() {
        return;
    }
    // The check about to run recomputes them first anyway; once the game is over, the loop
    // stops without a check, so nothing is recomputed (the recording changes nothing).
    if g.dirty && g.result.is_none() {
        g.recompute();
    }
    let g: &Game = g;
    let mut step = state_step(g, "top");
    step.insert(
        "pending".into(),
        J::Array(pending_json(g, &g.pending_triggers)),
    );
    let pre = pre_of(g);
    let orders: BTreeSet<u64> = g.pending_triggers.iter().map(|t| t.order).collect();
    with_rec(|r| {
        if !orders.is_subset(&r.pending_before) {
            r.eventful = true;
        }
        r.steps.push(J::Object(step));
        r.pre = Some(pre);
        r.pending_before = orders;
        r.check_events = Some(Vec::new());
    });
}

/// Called after each check of state-based actions.
pub fn after_check(g: &Game, performed: bool) {
    if !recording() {
        return;
    }
    let mut actions = Vec::new();
    let (pre, mut events) = ACTIVE.with(|a| {
        a.borrow_mut()
            .last_mut()
            .map(|r| (r.pre.take(), r.check_events.take().unwrap_or_default()))
            .unwrap_or_default()
    });
    events.extend(g.events.iter().cloned());
    if let Some(pre) = pre {
        actions = actions_of(g, &pre, &events);
    }
    with_rec(|r| {
        r.eventful |= performed;
        r.steps
            .push(json!({"at": "check", "performed": performed, "actions": actions}));
    });
}

/// The orders of the abilities waiting now, while a recording is on (for
/// [`after_state_triggers_start`] and [`after_momentary_state`]).
pub fn pending_orders(g: &Game) -> BTreeSet<u64> {
    if !recording() {
        return BTreeSet::new();
    }
    g.pending_triggers.iter().map(|t| t.order).collect()
}

/// Called after the loop checked state triggers in the state it starts from, before its
/// first check (CR 603.8): `{"at": "state_triggers", "start": true, "new": [...]}`, before
/// the first top, whose waiting abilities include them. `before`: the orders of those
/// waiting before that look ([`pending_orders`]).
pub fn after_state_triggers_start(g: &Game, before: &BTreeSet<u64>) {
    if !recording() {
        return;
    }
    let new = new_state_triggers(g, before);
    with_rec(|r| {
        r.steps
            .push(json!({"at": "state_triggers", "start": true, "new": new}));
    });
}

/// The state triggers waiting now that weren't among those of the orders `before`.
fn new_state_triggers(g: &Game, before: &BTreeSet<u64>) -> Vec<J> {
    let new: Vec<PendingTrigger> = g
        .pending_triggers
        .iter()
        .filter(|t| !before.contains(&t.order) && trigger_flags(&t.ability).1)
        .cloned()
        .collect();
    pending_json(g, &new)
}

/// Called after the engine looked for state triggers in a state that is about to change again
/// ([`Game::momentary_state`], CR 603.8), so that the loop's other steps may not show it:
/// `{"at": "moment", "state": {...}, "new": [...]}`. `before`: the orders of the abilities
/// waiting before that look ([`pending_orders`]).
pub fn after_momentary_state(g: &Game, before: &BTreeSet<u64>) {
    if !recording() {
        return;
    }
    let mut step = state_step(g, "moment");
    step.insert("new".into(), J::Array(new_state_triggers(g, before)));
    with_rec(|r| r.steps.push(J::Object(step)));
}

/// Called after the loop checked state triggers between two checks, after one that
/// performed something (CR 603.8): `{"at": "state_triggers", "between": true, "new": [...]}`.
/// The next state's waiting abilities include them; the harness compares them apart from
/// what the check triggered.
pub fn after_state_triggers_between(g: &Game) {
    if !recording() {
        return;
    }
    // (Of the waiting abilities new since the top, the state triggers: the check's own may
    // be among them too, if it processed its events itself, a player losing.)
    let before = ACTIVE.with(|a| {
        a.borrow()
            .last()
            .map(|r| r.pending_before.clone())
            .unwrap_or_default()
    });
    let new = new_state_triggers(g, &before);
    with_rec(|r| {
        r.steps
            .push(json!({"at": "state_triggers", "between": true, "new": new}));
    });
}

/// Called after the loop checked state triggers (CR 603.8).
pub fn after_state_triggers(g: &Game) {
    if !recording() {
        return;
    }
    let before = ACTIVE.with(|a| {
        a.borrow()
            .last()
            .map(|r| r.pending_before.clone())
            .unwrap_or_default()
    });
    let new: Vec<PendingTrigger> = g
        .pending_triggers
        .iter()
        .filter(|t| !before.contains(&t.order))
        .cloned()
        .collect();
    let stack = g.stack.len();
    let orders: BTreeSet<u64> = g.pending_triggers.iter().map(|t| t.order).collect();
    let second_waiting: Vec<(ObjectId, u64)> = g
        .pending_triggers
        .iter()
        .filter(|t| crate::triggers::triggers_on_an_ability_triggering(&t.ability))
        .map(|t| (t.source, t.ability.uid))
        .collect();
    with_rec(|r| {
        r.steps
            .push(json!({"at": "state_triggers", "new": pending_json(g, &new)}));
        r.pending_before = orders;
        r.stack_before = stack;
        r.second_waiting = second_waiting;
    });
}

/// Called after the waiting triggered abilities were put on the stack.
pub fn after_placement(g: &Game) {
    if !recording() {
        return;
    }
    let (from, mut waiting) = ACTIVE.with(|a| {
        a.borrow_mut()
            .last_mut()
            .map(|r| (r.stack_before, std::mem::take(&mut r.second_waiting)))
            .unwrap_or_default()
    });
    let mut placed = Vec::new();
    // The abilities that triggered on one of these triggering and went on the stack in the
    // second part of the process (CR 603.3b), as waiting abilities in the reference's terms.
    let mut second = Vec::new();
    for &id in g.stack.iter().skip(from) {
        let si = g.obj(id).stack.as_deref();
        if let Some(StackKind::Triggered { source, ability }) = si.map(|s| &s.kind) {
            placed.push(json!({
                "source": source.0,
                "controller": g.obj(id).controller.0,
                "label": label(ability),
            }));
            // (Those already waiting were listed as waiting abilities.)
            let was_waiting = waiting
                .iter()
                .position(|w| *w == (*source, ability.uid))
                .map(|i| waiting.remove(i))
                .is_some();
            if crate::triggers::triggers_on_an_ability_triggering(ability) && !was_waiting {
                let ev = si.and_then(|s| s.event.clone()).unwrap_or_default();
                second.push(json!({
                    "source": source.0,
                    "controller": g.obj(id).controller.0,
                    "label": label(ability),
                    "kind": ability_kind_json(g, *source, ability, &ev),
                    "on_ability_triggering": true,
                    "state_trigger": false,
                    "from_scheme": g.try_obj(*source).is_some_and(|o| o.is(CardType::Scheme)),
                    "about_object": ev.object.map(|o| o.0),
                    "about_player": ev.player.map(|p| p.0),
                }));
            }
        }
    }
    with_rec(|r| {
        r.eventful = true;
        r.steps
            .push(json!({"at": "place", "placed": placed, "second": second}));
        r.pending_before = BTreeSet::new();
    });
}

/// Called as [`Game::settle`] ends.
pub fn end(g: &Game, mut started: Started, did: bool) {
    let Some(depth) = started.0.take() else {
        return;
    };
    let Some(rec) = ACTIVE.with(|a| {
        let mut a = a.borrow_mut();
        a.truncate(depth + 1);
        a.pop()
    }) else {
        return;
    };
    if !rec.eventful && !has_sink() {
        return;
    }
    let result = g.result.as_ref().map(|_| {
        let winners: Vec<u8> = g
            .players
            .iter()
            .filter(|p| p.has_won)
            .map(|p| p.id.0)
            .collect();
        json!({"winners": winners, "draw": winners.is_empty()})
    });
    // The steps are moved into the record (`json!` would serialize a deep copy of them).
    let mut record = Map::new();
    record.insert("eventful".into(), json!(rec.eventful));
    record.insert("steps".into(), J::Array(rec.steps));
    record.insert("did".into(), json!(did));
    record.insert("result".into(), json!(result));
    record.insert("priority".into(), json!(g.turn.priority.map(|p| p.0)));
    record.insert("cleanup".into(), json!(g.turn.step == Step::Cleanup));
    record.insert("turn".into(), json!(g.turn.number));
    let record = J::Object(record);
    if has_sink() {
        SINK.with(|s| {
            if let Some(f) = s.borrow_mut().as_mut() {
                f(record);
            }
        });
        return;
    }
    if let Some(dir) = snapshot_dir() {
        let test = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let mut record = record;
        record["test"] = json!(test);
        write_line(dir, &record);
    }
}

// ----- what a check did -----

fn pre_of(g: &Game) -> Pre {
    let mut pre = Pre::default();
    for id in g.live_objects() {
        let o = g.obj(id);
        // Libraries, abilities on the stack and prepared copies aren't exported (see
        // `export`).
        if matches!(o.zone, Zone::Library(_))
            || o.kind == ObjKind::StackAbility
            || (o.zone == Zone::Exile && crate::designations::is_prepared_copy(g, id))
        {
            continue;
        }
        pre.objects
            .push((id, o.zone, o.counters.clone(), o.attached_to, o.kind));
        if o.zone == Zone::Battlefield && o.is(CardType::Battle) {
            pre.protectors.push((id, crate::battle::protector(g, id)));
        }
        if o.zone == Zone::Battlefield {
            pre.sectors
                .push((id, o.sector.as_ref().map(|s| s.to_string())));
            let n = shields(g, id);
            if n > 0 {
                pre.shields.insert(id, n);
            }
        }
    }
    pre.regenerated = g.history.regenerated.len();
    pre.bestowed = g
        .battlefield
        .iter()
        .copied()
        .filter(|id| crate::kw::bestow::is_bestowed(g, *id))
        .collect();
    pre.loss_effects = g
        .replacements
        .iter()
        .filter(|r| matches!(r.def.event, ReplacementEvent::LoseGame(_)) && r.uses != Some(0))
        .map(|r| (r.id, r.controller))
        .collect();
    pre.players = g
        .players
        .iter()
        .map(|p| (p.has_lost, p.left_game, p.speed))
        .collect();
    pre
}

/// The object a check's zone change turned into `id`, if one did.
fn minted_from(events: &[crate::events::Event], id: ObjectId) -> Option<ObjectId> {
    events.iter().find_map(|e| match e {
        crate::events::Event::ZoneChange { old, new, .. } if *new == id => Some(*old),
        _ => None,
    })
}

fn cause_name(c: &crate::events::MoveCause) -> &'static str {
    use crate::events::MoveCause as M;
    match c {
        M::StateBased => "state_based",
        M::Destroy => "destroy",
        M::Sacrifice => "sacrifice",
        M::Commander => "commander",
        _ => "other",
    }
}

fn actions_of(g: &Game, pre: &Pre, events: &[crate::events::Event]) -> Vec<J> {
    let mut out = Vec::new();
    let mut moved: BTreeSet<ObjectId> = BTreeSet::new();
    let exported: BTreeSet<ObjectId> = pre.objects.iter().map(|o| o.0).collect();
    for e in events {
        if let crate::events::Event::ZoneChange {
            old,
            new,
            from,
            to,
            cause,
            ..
        } = e
        {
            // Cards drawn from a library (not exported: Lich's Mirror's draw), and objects
            // that weren't there as the check began nor made by it (a token a replacement
            // effect created, Kalitas).
            if matches!(from, Zone::Library(_))
                || (!exported.contains(old) && minted_from(events, *old).is_none())
            {
                continue;
            }
            // Objects that came into existence during the check (a card a check put
            // into a graveyard, then removed as its owner left the game) are named by
            // the object they were before ("^<old id>").
            let name = |id: ObjectId| -> J {
                if exported.contains(&id) {
                    json!(id.0)
                } else {
                    json!(format!(
                        "^{}",
                        minted_from(events, id).map(|o| o.0).unwrap_or(id.0)
                    ))
                }
            };
            moved.insert(*old);
            let object = name(*old);
            out.push(json!({
                "a": "move",
                "owner": g.obj(*old).owner.0,
                "object": object,
                "new": new.0,
                "from": zone_name(*from),
                "to": zone_name(*to),
                "cause": cause_name(cause),
            }));
        }
    }
    // Objects a zone change of the check made that then stopped existing without an event
    // (removed from the game as their owner left it, 800.4a).
    for e in events {
        if let crate::events::Event::ZoneChange { old, new, .. } = e {
            if !moved.contains(new)
                && g.try_obj(*new)
                    .is_some_and(|o| o.zone == Zone::Nowhere && o.next.is_none())
            {
                out.push(json!({"a": "move", "object": format!("^{}", old.0), "to": "nowhere", "cause": "other"}));
            }
        }
    }
    for (id, zone, counters, attached, kind) in &pre.objects {
        let o = g.obj(*id);
        if moved.contains(id) {
            // Unattached before it moved: its creature had left (CR 701.3d; the check
            // began with that), then this check put it into the graveyard (704.5m). One
            // that left while attached isn't "unattached" in the reference's terms.
            if attached.is_some() && o.attached_to.is_none() {
                out.push(json!({"a": "unattach", "object": id.0}));
            }
            continue;
        }
        if o.zone == Zone::Nowhere && *zone != Zone::Nowhere {
            // (A token still on the battlefield didn't cease to exist, CR 704.5d: it left the
            // game with its owner, phased out, so without a zone-change event, 702.26k.)
            if *zone != Zone::Battlefield
                && matches!(
                    kind,
                    ObjKind::Token | ObjKind::CardCopy | ObjKind::SpellCopy
                )
            {
                out.push(json!({"a": "cease", "object": id.0}));
            } else {
                out.push(json!({"a": "move", "object": id.0, "from": zone_name(*zone), "to": "nowhere", "cause": "other"}));
            }
            continue;
        }
        if o.next.is_some() {
            // A new object without a zone change: a scheme or phenomenon put on the bottom
            // of its deck in the command zone (CR 904.4, 901.4).
            let cmd = *zone == Zone::Command
                && (o.is(CardType::Scheme) || o.is(CardType::Phenomenon) || o.is(CardType::Plane));
            out.push(json!({"a": "move", "object": id.0, "from": zone_name(*zone), "to": zone_name(g.obj(g.current(*id)).zone), "cause": "silent", "set_aside": cmd}));
            continue;
        }
        for (k, n) in counters {
            let now = o.counter(k);
            if now < *n {
                out.push(json!({"a": "counters", "object": id.0, "counter": k.to_string(), "amount": n - now}));
            }
        }
        if attached.is_some() && o.attached_to != *attached {
            out.push(json!({"a": "unattach", "object": id.0}));
        }
    }
    // Bestowed Auras that ceased to be bestowed (CR 702.103f).
    for id in &pre.bestowed {
        if g.is_live(*id)
            && g.obj(*id).zone == Zone::Battlefield
            && !crate::kw::bestow::is_bestowed(g, *id)
        {
            out.push(json!({"a": "unbestow", "object": id.0}));
        }
    }
    // One-shot loss replacements used up (for the decision's replay; not compared).
    for (rid, p) in &pre.loss_effects {
        if !g
            .replacements
            .iter()
            .any(|r| r.id == *rid && r.uses != Some(0))
        {
            out.push(
                json!({"a": "loss_effect_used", "player": p.0, "label": format!("effect {rid}")}),
            );
        }
    }
    // Regenerations (CR 701.19): by a shield (one used up) or by a static ability.
    for r in g.history.regenerated.iter().skip(pre.regenerated) {
        let before = pre.shields.get(r).copied().unwrap_or(0);
        let by_static = shields(g, *r) >= before;
        out.push(json!({"a": "regenerated", "object": r.0, "by_static": by_static}));
    }
    for (id, before) in &pre.protectors {
        if g.is_live(*id) && g.obj(*id).zone == Zone::Battlefield {
            let now = crate::battle::protector(g, *id);
            if now != *before {
                out.push(json!({"a": "protector", "battle": id.0, "player": now.map(|p| p.0)}));
            }
        }
    }
    for (id, before) in &pre.sectors {
        if g.is_live(*id) && g.obj(*id).zone == Zone::Battlefield {
            let now = g.obj(*id).sector.as_ref().map(|s| s.to_string());
            if now != *before {
                out.push(json!({"a": "sector", "object": id.0, "sector": now}));
            }
        }
    }
    for (i, (lost, left, speed)) in pre.players.iter().enumerate() {
        let p = &g.players[i];
        if p.has_lost && !lost {
            out.push(json!({"a": "lost", "player": i}));
        }
        if p.left_game && !left {
            out.push(json!({"a": "left", "player": i}));
        }
        if speed.is_none() && p.speed.is_some() {
            out.push(json!({"a": "speed", "player": i}));
        }
    }
    out
}

/// Regeneration shields on a permanent (CR 701.19a): regeneration effects locked to it.
fn shields(g: &Game, id: ObjectId) -> u32 {
    g.replacements
        .iter()
        .filter(|r| matches!(r.def.action, ReplacementAction::Regenerate))
        .filter(|r| r.objects.as_ref().is_some_and(|v| v.contains(&id)))
        .map(|r| r.uses.unwrap_or(1).min(1000))
        .sum()
}

// ----- the state -----

/// Why a state isn't exported.
pub type Skip = String;

fn zone_name(z: Zone) -> &'static str {
    match z {
        Zone::Battlefield => "battlefield",
        Zone::Stack => "stack",
        Zone::Graveyard(_) => "graveyard",
        Zone::Hand(_) => "hand",
        Zone::Library(_) => "library",
        Zone::Exile => "exile",
        Zone::Command => "command",
        Zone::Ante => "ante",
        _ => "nowhere",
    }
}

fn card_type(t: CardType) -> Option<&'static str> {
    Some(match t {
        CardType::Artifact => "artifact",
        CardType::Battle => "battle",
        CardType::Creature => "creature",
        CardType::Enchantment => "enchantment",
        CardType::Instant => "instant",
        CardType::Kindred => "kindred",
        CardType::Land => "land",
        CardType::Planeswalker => "planeswalker",
        CardType::Sorcery => "sorcery",
        CardType::Dungeon => "dungeon",
        CardType::Scheme => "scheme",
        CardType::Phenomenon => "phenomenon",
        CardType::Plane => "plane",
        _ => return None,
    })
}

fn supertype(t: Supertype) -> Option<&'static str> {
    Some(match t {
        Supertype::Legendary => "legendary",
        Supertype::World => "world",
        Supertype::Basic => "basic",
        Supertype::Snow => "snow",
        Supertype::Ongoing => "ongoing",
    })
}

fn color(c: Color) -> &'static str {
    match c {
        Color::White => "white",
        Color::Blue => "blue",
        Color::Black => "black",
        Color::Red => "red",
        Color::Green => "green",
    }
}

/// The label of a triggered ability: its Oracle text, or, without text, its structural
/// fingerprint (the same for the ability on its source, waiting and on the stack).
pub fn label(a: &AbilityDef) -> String {
    crate::layers_export::ability_name(a)
}

fn has_kw(o: &GameObject, k: KeywordKind) -> bool {
    o.chars
        .abilities
        .iter()
        .filter_map(|a| a.keyword())
        .any(|kw| kw.kind == k)
}

/// The chapter numbers of a chapter ability (CR 715.2), if it is one.
fn chapters_of(a: &AbilityDef) -> Vec<u32> {
    match &a.kind {
        AbilityKind::Triggered(t) => match &t.trigger {
            TriggerCond::Custom(name) => name
                .strip_prefix("chapter:")
                .map(|n| {
                    n.split(',')
                        .filter_map(|p| p.trim().parse::<u32>().ok())
                        .collect()
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

fn ability_kind_json(g: &Game, source: ObjectId, a: &AbilityDef, event: &EventInfo) -> J {
    let ch = chapters_of(a);
    if ch.is_empty() {
        if is_room_ability(a) {
            return json!("room");
        }
        return json!("other");
    }
    // The chapter that triggered: the lore count reached, else the greatest.
    let reached = if event.amount > 0 {
        ch.iter()
            .copied()
            .filter(|n| *n <= event.amount as u32)
            .max()
    } else {
        None
    };
    let n = reached.unwrap_or_else(|| ch.iter().copied().max().unwrap_or(0));
    let fin = g
        .try_obj(source)
        .and_then(crate::saga::final_chapter)
        .is_some_and(|f| f == n);
    json!({"chapter": {"chapter": n, "final_chapter": fin}})
}

fn is_room_ability(a: &AbilityDef) -> bool {
    matches!(&a.kind, AbilityKind::Triggered(t)
        if matches!(&t.trigger, TriggerCond::Custom(n) if n.starts_with(crate::dungeons::ROOM)))
}

/// Whether room `room` of the dungeon is its bottommost room (no arrows lead out of it).
fn bottommost_room(o: &GameObject, room: usize) -> bool {
    o.chars.abilities.iter().any(|a| match &a.kind {
        AbilityKind::Triggered(t) => match &t.trigger {
            TriggerCond::Custom(n) => n
                .strip_prefix(crate::dungeons::ROOM)
                .and_then(|r| r.split_once('>'))
                .is_some_and(|(i, leads)| {
                    i.trim().parse::<usize>().ok() == Some(room) && leads.trim().is_empty()
                }),
            _ => false,
        },
        _ => false,
    })
}

fn trigger_flags(a: &AbilityDef) -> (bool, bool) {
    match &a.kind {
        AbilityKind::Triggered(t) => (
            crate::triggers::triggers_on_an_ability_triggering(a),
            matches!(t.trigger, TriggerCond::State(_) | TriggerCond::StateOf(_)),
        ),
        _ => (false, false),
    }
}

fn pending_json(g: &Game, list: &[PendingTrigger]) -> Vec<J> {
    let mut v: Vec<&PendingTrigger> = list.iter().collect();
    v.sort_by_key(|t| t.order);
    v.into_iter()
        .map(|t| {
            let (on_triggering, state) = trigger_flags(&t.ability);
            let from_scheme = g.try_obj(t.source).is_some_and(|o| o.is(CardType::Scheme));
            json!({
                "order": t.order,
                "source": t.source.0,
                "controller": t.controller.0,
                "label": label(&t.ability),
                "kind": ability_kind_json(g, t.source, &t.ability, &t.event),
                "on_ability_triggering": on_triggering,
                "state_trigger": state,
                "from_scheme": from_scheme,
                "about_object": t.event.object.map(|o| o.0),
                "about_player": t.event.player.map(|p| p.0),
            })
        })
        .collect()
}

/// Exports the game state in the reference's `State` JSON (see the module docs). The game's
/// characteristics must be current.
pub fn export(g: &Game) -> Result<J, Skip> {
    match g.config.variant {
        Variant::GrandMelee => return Err("Grand Melee (several stacks)".into()),
        Variant::Vanguard => return Err("Vanguard".into()),
        _ => {}
    }
    // Limited range of influence (CR 801): the players within each player's range, as
    // determined when the turn began (801.2c). Emperors (CR 809).
    let ranged = crate::multiplayer::range::option_used(g);
    let emperor = g.config.variant == Variant::Emperor;
    let emperor_seats = if emperor {
        let teams: Vec<u8> = g.players.iter().map(|q| q.team).collect();
        crate::multiplayer::setup::emperor_seats(&teams)
    } else {
        Vec::new()
    };
    let two_headed = g.config.variant == Variant::TwoHeadedGiant;
    let n = g.players.len();
    let mut players = Vec::new();
    let mut objects = Vec::new();
    let mut next_synthetic = g.objects.len() as u32 + 1_000_000;
    let teams_used = two_headed || g.config.teams.is_some() || g.uses_shared_team_turns();
    for i in 0..n {
        let pid = g.seat_in_turn_order(PlayerId(0), i);
        let p = g.player(pid);
        let mut pj = Map::new();
        pj.insert("id".into(), json!(pid.0));
        pj.insert("life".into(), json!(p.life));
        pj.insert("poison".into(), json!(p.poison()));
        pj.insert(
            "drew_from_empty_library".into(),
            json!(p.drew_from_empty_library),
        );
        if teams_used || emperor {
            pj.insert("team".into(), json!(p.team));
        }
        if ranged && crate::multiplayer::range::range_of(g, pid).is_some() {
            let within: Vec<u8> = match g.multiplayer.range.within.get(&pid) {
                Some(v) => v.iter().map(|q| q.0).collect(),
                None => g
                    .player_ids()
                    .into_iter()
                    .filter(|q| crate::multiplayer::range::player_in_range(g, pid, *q))
                    .map(|q| q.0)
                    .collect(),
            };
            pj.insert("range".into(), json!(within));
        }
        if emperor_seats.contains(&pid.idx()) {
            pj.insert("emperor".into(), json!(true));
        }
        pj.insert("left_game".into(), json!(!p.in_game()));
        pj.insert(
            "starting_life".into(),
            json!(g.eval_value(&Value::StartingLife, &Ctx::new(None, pid))),
        );
        pj.insert("lost".into(), json!(p.has_lost));
        if let Some(s) = p.speed {
            pj.insert("speed".into(), json!(s));
        }
        if g.config.variant == Variant::Commander && !g.config.brawl {
            let cd: BTreeMap<String, u32> = p
                .commander_damage
                .iter()
                .map(|(k, v)| (k.to_string(), *v))
                .collect();
            pj.insert("commander_damage".into(), json!(cd));
        }
        if p.in_game() {
            // Facts the engine evaluates, as emblems of the player.
            let mut statics = Vec::new();
            if g.cant_lose_game(pid) {
                statics.push(json!({"effect": {"kind": "cant_lose"}}));
            }
            if crate::life_totals::ignores_zero_life(g, pid)
                || (two_headed
                    && crate::life_totals::team_ignores_zero_life(g, &g.team_members(pid)))
            {
                statics.push(json!({"effect": {"kind": "dont_lose_for_zero_life"}}));
            }
            if !statics.is_empty() {
                objects.push(json!({
                    "id": next_synthetic,
                    "name": "(engine: player effects)",
                    "owner": pid.0,
                    "controller": pid.0,
                    "zone": "command",
                    "card_types": ["emblem"],
                    "statics": statics,
                }));
                next_synthetic += 1;
            }
        }
        if p.mods
            .iter()
            .any(|m| matches!(m, PlayerModification::ProtectionFrom(_)))
        {
            let auras_on_player = g
                .permanent_ids()
                .iter()
                .any(|id| g.obj(*id).attached_to == Some(Entity::Player(pid)));
            if auras_on_player {
                return Err("protection on a player with Auras attached".into());
            }
        }
        if g.config.variant == Variant::Planechase || g.config.planechase {
            pj.insert(
                "planar_controller".into(),
                json!(crate::planechase::planar_controller(g) == Some(pid)),
            );
        }
        players.push(J::Object(pj));
    }
    // "If you would lose the game, instead ..." (CR 614, 104.3): static abilities onto
    // their sources (permanents), one-shot effects ("the next time you would lose the game
    // this turn") onto their players, labelled by the effect.
    let mut lose_replacements: BTreeMap<ObjectId, J> = BTreeMap::new();
    for (src, _, _, _, d) in &g.statics.replacements {
        if !matches!(d.event, ReplacementEvent::LoseGame(_)) {
            continue;
        }
        if g.obj(*src).zone != Zone::Battlefield || g.obj(*src).phased_out {
            return Err("replacement effect on losing the game: not of a permanent".into());
        }
        let ins = loss_instructions(d)
            .map_err(|w| format!("replacement effect on losing the game: {w}"))?;
        lose_replacements.insert(
            *src,
            json!({"kind": "loss_replacement", "instructions": ins}),
        );
    }
    for r in &g.replacements {
        // (A used-up one stays listed with no uses left.)
        if !matches!(r.def.event, ReplacementEvent::LoseGame(_)) || r.uses == Some(0) {
            continue;
        }
        if r.uses != Some(1) {
            return Err("replacement effect on losing the game: not a one-shot effect".into());
        }
        let ins = loss_instructions(&r.def)
            .map_err(|w| format!("replacement effect on losing the game: {w}"))?;
        let pj = players
            .iter_mut()
            .find(|p| p["id"] == json!(r.controller.0))
            .ok_or("replacement effect on losing the game: no such player")?;
        let list = pj
            .as_object_mut()
            .ok_or("player")?
            .entry("loss_replacements")
            .or_insert(json!([]));
        if let J::Array(a) = list {
            a.push(json!({"label": format!("effect {}", r.id), "instructions": ins}));
        }
    }
    let mut teams = Vec::new();
    if two_headed {
        let mut seen = BTreeSet::new();
        for p in &g.players {
            if seen.insert(p.team) {
                let members: Vec<&Player> = g
                    .players
                    .iter()
                    .filter(|q| q.team == p.team && q.in_game())
                    .collect();
                let life = members.first().map(|q| q.life).unwrap_or(p.life);
                let poison: u32 = members.iter().map(|q| q.poison()).sum();
                teams.push(json!({"team": p.team, "life": life, "poison": poison}));
            }
        }
    }
    let mut tx = Tx {
        g,
        translated: Vec::new(),
        untranslated: Vec::new(),
        lose_replacements,
    };
    for id in g.live_objects() {
        let o = g.obj(id);
        if matches!(o.kind, ObjKind::StackAbility) {
            continue;
        }
        if matches!(o.zone, Zone::Library(_)) {
            continue;
        }
        if zone_name(o.zone) == "nowhere" {
            continue;
        }
        // A prepared permanent's copy in exile (CR 723.3c, an exception to 704.5e the
        // reference doesn't have): left out.
        if o.zone == Zone::Exile && crate::designations::is_prepared_copy(g, id) {
            continue;
        }
        objects.push(tx.object(id)?);
    }
    let mut stack = Vec::new();
    for &id in &g.stack {
        let o = g.obj(id);
        let si = o.stack.as_deref();
        let (kind, source, lab, ak) = match si.map(|s| &s.kind) {
            Some(StackKind::Triggered { source, ability }) => (
                "triggered_ability",
                *source,
                label(ability),
                ability_kind_json(
                    g,
                    *source,
                    ability,
                    &g.stack_ctx(id).event.clone().unwrap_or_default(),
                ),
            ),
            Some(StackKind::Activated { source, ability }) => {
                ("activated_ability", *source, label(ability), json!("other"))
            }
            _ => {
                let k = if o.kind == ObjKind::SpellCopy {
                    "spell_copy"
                } else {
                    "spell"
                };
                (k, id, o.chars.name.to_string(), json!("other"))
            }
        };
        let (state_trigger, from_scheme) = match si.map(|s| &s.kind) {
            // (A copy of a state trigger didn't trigger, CR 707.10: it doesn't keep the
            // ability from triggering again, CR 603.8.)
            Some(StackKind::Triggered { ability, source }) => (
                trigger_flags(ability).1 && si.is_some_and(|s| s.window.from.is_none()),
                g.try_obj(*source).is_some_and(|s| s.is(CardType::Scheme)),
            ),
            _ => (false, false),
        };
        stack.push(json!({
            "kind": kind,
            "source": source.0,
            "controller": o.controller.0,
            "label": lab,
            "ability_kind": ak,
            "state_trigger": state_trigger,
            "from_scheme": from_scheme,
            // For the comparison of sector designations (CR 702.158b; not the reference's).
            "space_sculptor": o.kind == ObjKind::StackAbility
                && g.obj(source).chars.has_keyword(KeywordKind::SpaceSculptor),
        }));
    }
    let pending: Vec<J> = pending_json(g, &g.pending_triggers);
    let variant = json!({
        "two_headed_giant": two_headed,
        "shared_team_turns": g.uses_shared_team_turns(),
        "commander": g.config.variant == Variant::Commander,
        "archenemy": g.config.variant == Variant::Archenemy || g.config.archenemy,
        "planechase": g.config.variant == Variant::Planechase || g.config.planechase,
        "emperor": emperor,
    });
    let cleanup = g.turn.step == Step::Cleanup && g.turn.stage != Stage::Priority;
    let translated: Vec<J> = tx.translated.iter().map(|(s, l)| json!([s.0, l])).collect();
    let untranslated: Vec<J> = tx
        .untranslated
        .iter()
        .map(|(s, l, w)| json!([s.0, l, w]))
        .collect();
    // Replacement effects on zone changes (the reference models only regeneration).
    let moves_replaced = |e: &ReplacementEvent, a: &ReplacementAction| {
        matches!(
            e,
            ReplacementEvent::ZoneChange { .. }
                | ReplacementEvent::Dies(_)
                | ReplacementEvent::Destroy(_)
        ) && !matches!(a, ReplacementAction::Regenerate)
    };
    // Finality counters (CR 122.1h): "if it would be put into a graveyard from the
    // battlefield, exile it instead".
    let finality = g
        .permanent_ids()
        .iter()
        .any(|id| g.obj(*id).counter("finality") > 0);
    let zone_replacements = finality
        || g.statics
            .replacements
            .iter()
            .any(|(_, _, _, _, d)| moves_replaced(&d.event, &d.action))
        || g.replacements
            .iter()
            .any(|r| moves_replaced(&r.def.event, &r.def.action));
    // Umbra armor (CR 702.89a): a destruction replacement of an Aura's keyword.
    let umbra_armor = g.permanent_ids().iter().any(|id| {
        let o = g.obj(*id);
        o.attached_to.is_some() && has_kw(o, KeywordKind::UmbraArmor)
    });
    // Replacement effects on destruction other than regeneration (Emergence Auras,
    // umbra armor's keyword is flagged apart).
    let destroy_replacement = |e: &ReplacementEvent, a: &ReplacementAction| {
        matches!(e, ReplacementEvent::Destroy(_)) && !matches!(a, ReplacementAction::Regenerate)
    };
    let destroy_replacements = g
        .statics
        .replacements
        .iter()
        .any(|(_, _, _, _, d)| destroy_replacement(&d.event, &d.action))
        || g.replacements
            .iter()
            .any(|r| destroy_replacement(&r.def.event, &r.def.action));
    // The Auras that go instead of what they're attached to, by either.
    let goes_instead: Vec<u32> = g
        .permanent_ids()
        .iter()
        .filter(|id| {
            let o = g.obj(**id);
            o.attached_to.is_some()
                && (has_kw(o, KeywordKind::UmbraArmor)
                    || g.statics.replacements.iter().any(|(source, _, _, _, d)| {
                        source == *id && destroy_replacement(&d.event, &d.action)
                    }))
        })
        .map(|id| id.0)
        .collect();
    // The permanents whose destruction an effect replaces with only removing the damage on them
    // (Pyramids).
    let mut healed_instead: BTreeSet<u32> = BTreeSet::new();
    let mut heals = |of: Option<&[ObjectId]>, source: Option<ObjectId>, by, d: &ReplacementDef| {
        let (ReplacementEvent::Destroy(f), true) = (&d.event, only_heals(&d.action)) else {
            return;
        };
        let ctx = Ctx::new(source, by);
        let ids = g.permanent_ids().into_iter();
        let ids = ids.filter(|id| of.is_none_or(|v| v.contains(id)) && g.matches(*id, f, &ctx));
        healed_instead.extend(ids.map(|id| id.0));
    };
    for (source, by, _, _, d) in &g.statics.replacements {
        heals(None, Some(*source), *by, d);
    }
    for r in &g.replacements {
        heals(r.objects.as_deref(), r.source, r.controller, &r.def);
    }
    // The permanents that lose all their counters of a kind and are healed instead of being
    // destroyed, with that kind.
    let mut counters_instead: BTreeSet<(u32, &str)> = BTreeSet::new();
    for (source, controller, _, _, d) in &g.statics.replacements {
        if let Some((f, kind)) = counters_removed_instead(d) {
            let ctx = Ctx::new(Some(*source), *controller);
            let ids = g.permanent_ids().into_iter();
            let saved = ids.filter(|id| g.matches(*id, f, &ctx));
            counters_instead.extend(saved.map(|id| (id.0, kind.as_str())));
        }
    }
    Ok(json!({
        "zone_replacements": zone_replacements,
        "destroy_replacements": destroy_replacements,
        "umbra_armor": umbra_armor,
        "goes_instead": goes_instead,
        "healed_instead": healed_instead,
        "counters_instead": counters_instead,
        "players": players,
        "active_player": g.turn.active.0,
        "priority_player": g.turn.priority.map(|p| p.0),
        "variant": variant,
        "teams": teams,
        "objects": objects,
        "stack": stack,
        "pending_triggers": pending,
        "cleanup_step": cleanup,
        "game_over": g.result.as_ref().map(|_| {
            let winners: Vec<u8> = g.players.iter().filter(|p| p.has_won).map(|p| p.id.0).collect();
            json!({"winners": winners, "draw": winners.is_empty()})
        }),
        "next_id": g.objects.len() as u32 + 2_000_000,
        "translated": translated,
        "untranslated": untranslated,
    }))
}

/// Whether a replacement of a destruction only removes the damage marked on the permanent.
fn only_heals(a: &ReplacementAction) -> bool {
    let ReplacementAction::Instead(e) = a else {
        return false;
    };
    matches!(e.as_ref(), Effect::Custom(what) if what == crate::kw::umbra_armor::REMOVE_DAMAGE)
}

/// "If [a permanent] would be destroyed, instead remove all [kind] counters from it and all
/// damage already dealt to it is healed" (Dr. McCoy, Surly Surgeon): which permanents, and the
/// kind of counters.
fn counters_removed_instead(d: &ReplacementDef) -> Option<(&Filter, &CounterKind)> {
    let (ReplacementEvent::Destroy(f), ReplacementAction::Instead(e)) = (&d.event, &d.action)
    else {
        return None;
    };
    let Effect::Seq(steps) = e.as_ref() else {
        return None;
    };
    let [Effect::RemoveCounters {
        what: Sel::TriggerObject,
        kind: Some(kind),
        n: Value::CountersOn(of, Some(counted)),
    }, Effect::KeywordAction {
        action: KeywordAction::Heal,
        what: Sel::TriggerObject,
        ..
    }] = steps.as_slice()
    else {
        return None;
    };
    (kind == counted && matches!(of.as_ref(), Sel::TriggerObject)).then_some((f, kind))
}

struct Tx<'a> {
    g: &'a Game,
    /// (source, label) of every translated triggered ability.
    translated: Vec<(ObjectId, String)>,
    /// (source, label, why) of every triggered ability with no translation.
    untranslated: Vec<(ObjectId, String, String)>,
    /// Translated loss replacements by source.
    lose_replacements: BTreeMap<ObjectId, J>,
}

impl Tx<'_> {
    fn object(&mut self, id: ObjectId) -> Result<J, Skip> {
        let g = self.g;
        let o = g.obj(id);
        let c = &o.chars;
        let mut m = Map::new();
        m.insert("id".into(), json!(id.0));
        let names: Vec<&str> = c.names().collect();
        if c.is_legendary()
            && o.zone == Zone::Battlefield
            && (names.len() > 1 || c.all_creature_names)
        {
            return Err("legendary permanent with several names".into());
        }
        m.insert(
            "name".into(),
            json!(if o.face_down { "" } else { c.name.as_str() }),
        );
        m.insert("owner".into(), json!(o.owner.0));
        m.insert("controller".into(), json!(o.controller.0));
        if o.base_controller != o.owner {
            m.insert("default_controller".into(), json!(o.base_controller.0));
        }
        m.insert("zone".into(), json!(zone_name(o.zone)));
        m.insert("token".into(), json!(o.kind == ObjKind::Token));
        m.insert("card_copy".into(), json!(o.kind == ObjKind::CardCopy));
        m.insert("spell_copy".into(), json!(o.kind == ObjKind::SpellCopy));
        m.insert("phased_out".into(), json!(o.phased_out));
        m.insert("tapped".into(), json!(o.tapped));
        let mut types: Vec<&str> = CardType::ALL
            .iter()
            .filter(|t| c.is(**t))
            .filter_map(|t| card_type(*t))
            .collect();
        if o.kind == ObjKind::Emblem {
            types.push("emblem");
        }
        m.insert("card_types".into(), json!(types));
        let sups: Vec<&str> = [
            Supertype::Legendary,
            Supertype::World,
            Supertype::Basic,
            Supertype::Snow,
            Supertype::Ongoing,
        ]
        .into_iter()
        .filter(|s| c.has_supertype(*s))
        .filter_map(supertype)
        .collect();
        m.insert("supertypes".into(), json!(sups));
        let subs: Vec<String> = c.subtypes.iter().map(|s| s.to_string()).collect();
        m.insert("subtypes".into(), json!(subs));
        let colors: Vec<&str> = c.colors.iter().map(color).collect();
        m.insert("colors".into(), json!(colors));
        let on_bf = o.zone == Zone::Battlefield;
        if on_bf {
            let plus = o.counter(counters::PLUS1) as i64;
            let minus = o.counter(counters::MINUS1) as i64;
            m.insert("power".into(), json!(o.power() as i64 - plus + minus));
            m.insert(
                "toughness".into(),
                json!(o.toughness() as i64 - plus + minus),
            );
        } else {
            m.insert("power".into(), json!(o.power()));
            m.insert("toughness".into(), json!(o.toughness()));
        }
        let cs: BTreeMap<String, u32> = o
            .counters
            .iter()
            .filter(|(_, n)| **n > 0)
            .map(|(k, n)| (k.to_string(), *n))
            .collect();
        m.insert("counters".into(), json!(cs));
        m.insert("damage".into(), json!(o.damage));
        m.insert("deathtouch_damage".into(), json!(o.deathtouch_damage));
        m.insert(
            "indestructible".into(),
            json!(has_kw(o, KeywordKind::Indestructible)),
        );
        m.insert("timestamp".into(), json!(o.timestamp));
        // Keyword abilities (read by filters), and the objects that dealt it damage this
        // turn ("dealt damage by ~ this turn"; by object, CR 400.7).
        let mut kws: Vec<String> = c
            .abilities
            .iter()
            .filter_map(|a| a.keyword())
            .map(|k| k.kind.name().to_lowercase())
            .collect();
        kws.sort();
        kws.dedup();
        if !kws.is_empty() {
            m.insert("keywords".into(), json!(kws));
        }
        let damaged_by: Vec<u32> = g
            .history
            .damage_by_source
            .iter()
            .filter(|(_, t)| *t == id)
            .map(|(s, _)| s.0)
            .collect();
        if !damaged_by.is_empty() {
            m.insert("damaged_by_this_turn".into(), json!(damaged_by));
        }
        if c.has_supertype(Supertype::World) {
            m.insert("world_since".into(), json!(o.world_since.unwrap_or(0) + 1));
        }
        if on_bf {
            self.battlefield_facts(id, &mut m)?;
        }
        if o.is_commander {
            m.insert("commander".into(), json!(c.name.as_str()));
            m.insert(
                "entered_zone_since_last_check".into(),
                json!(g.commander_moved_since_last_sba.contains(&id)),
            );
        }
        if o.zone == Zone::Command && c.is(CardType::Dungeon) {
            let on_bottom = g
                .player(o.owner)
                .venture
                .is_some_and(|(d, room)| d == id && bottommost_room(o, room));
            m.insert("venture_on_bottommost_room".into(), json!(on_bottom));
        }
        if o.zone == Zone::Command && (c.is(CardType::Scheme) || c.is(CardType::Phenomenon)) {
            m.insert("face_up".into(), json!(!o.face_down));
        }
        // Triggered abilities in the reference's vocabulary.
        let mut triggers = Vec::new();
        for a in &c.abilities {
            // Undying and persist (CR 702.93a, 702.79a): "When this permanent dies, if
            // it had no +1/+1 (-1/-1) counters on it, ...".
            if let AbilityKind::Keyword(k) = &a.kind {
                let counter = match k.kind {
                    KeywordKind::Undying => counters::PLUS1,
                    KeywordKind::Persist => counters::MINUS1,
                    _ => continue,
                };
                if on_bf {
                    // Named as the keyword (the instance a granting effect gives may be
                    // worded "undying"; the waiting ability is named "Undying").
                    let lab = k.kind.name().to_string();
                    triggers.push(json!({"label": lab, "event": {"kind": "dies", "filter": {"this": true, "without_counter": counter}}}));
                    self.translated.push((id, lab));
                }
                continue;
            }
            let AbilityKind::Triggered(t) = &a.kind else {
                continue;
            };
            // The zones it functions from (CR 113.6): the reference reads whether the
            // source is there (looking back for abilities that look back).
            let zones = match t.zone {
                FunctionZone::Battlefield if on_bf => json!([]),
                FunctionZone::Command if o.zone == Zone::Command => json!([]),
                FunctionZone::BattlefieldOrCommand if on_bf || o.zone == Zone::Command => {
                    json!(["battlefield", "command"])
                }
                FunctionZone::Graveyard if on_bf || matches!(o.zone, Zone::Graveyard(_)) => {
                    json!(["graveyard"])
                }
                FunctionZone::Battlefield
                | FunctionZone::Command
                | FunctionZone::BattlefieldOrCommand
                | FunctionZone::Graveyard => continue,
                z => {
                    self.untranslated
                        .push((id, label(a), format!("functions from {z:?}")));
                    continue;
                }
            };
            if t.is_mana_ability {
                continue;
            }
            let lab = label(a);
            match trigger_json(g, id, o.controller, a, t, zones) {
                Ok(list) => {
                    triggers.extend(list);
                    self.translated.push((id, lab));
                }
                Err(why) => self.untranslated.push((id, lab, why)),
            }
        }
        m.insert("triggers".into(), J::Array(triggers));
        // Teysa Karlov (CR 603.2d).
        let mut statics: Vec<J> = Vec::new();
        if on_bf && !o.phased_out {
            for (src, _, e) in &g.statics.other {
                if *src != id {
                    continue;
                }
                if let StaticEffect::AdditionalTrigger { sources, cause } = e {
                    if dying_additional(sources, cause.as_deref()) {
                        statics.push(json!({"effect": {"kind": "dying_triggers_additional_time"}}));
                    } else if !additional_irrelevant(cause.as_deref()) {
                        let ctx = Ctx::new(Some(id), o.controller);
                        let j =
                            with_choices(g, &ctx, || additional_trigger(sources, cause.as_deref()))
                                .map_err(|w| format!("other additional-trigger effect: {w}"))?;
                        statics.push(json!({ "effect": j }));
                    }
                }
            }
            // "If [this] would be destroyed, regenerate it" (CR 701.19b).
            for (src, _, _, _, d) in &g.statics.replacements {
                if *src != id || !matches!(d.action, ReplacementAction::Regenerate) {
                    continue;
                }
                let affects = match &d.event {
                    ReplacementEvent::Destroy(f) if !d.optional => filter_why(f),
                    _ => Err("not a destruction".into()),
                }
                .map_err(|w| format!("static regeneration: {w}"))?;
                statics.push(json!({"effect": {"kind": "regenerate", "affects": affects}}));
            }
            if let Some(r) = self.lose_replacements.get(&id) {
                statics.push(json!({ "effect": r }));
            }
            if c.is_legendary() && crate::legend_rule::exempt(g, id) {
                statics.push(json!({"effect": {"kind": "legend_rule_doesnt_apply", "affects": {"this": true}}}));
            }
        }
        m.insert("statics".into(), J::Array(statics));
        Ok(J::Object(m))
    }

    fn battlefield_facts(&mut self, id: ObjectId, m: &mut Map<String, J>) -> Result<(), Skip> {
        let g = self.g;
        let o = g.obj(id);
        let c = &o.chars;
        if o.is_creature() && !o.phased_out {
            let lethal = o.damage > 0 && o.damage as i32 >= o.toughness();
            if crate::game_rules::lethal_damage_basis(g, id) != o.toughness() && o.damage > 0 {
                return Err("lethal damage by power".into());
            }
            if lethal && crate::game_rules::survives_lethal_damage(g, id) {
                return Err("lethal damage from one source only".into());
            }
            if crate::kw::keeps_unattached_aura(g, id) {
                return Err("bestowed Aura that's a creature".into());
            }
        }
        if c.is(CardType::Planeswalker)
            && o.loyalty() <= 0
            && crate::game_rules::keeps_zero_loyalty_planeswalker(g, id)
        {
            return Err("planeswalker kept at zero loyalty".into());
        }
        // A bestowed Aura (CR 702.103b): it ceases to be bestowed instead of going to the
        // graveyard (702.103f).
        if c.has_subtype("Aura") && crate::kw::bestow::is_bestowed(g, id) {
            m.insert("bestowed".into(), json!(true));
        } else if c.has_subtype("Aura") && crate::kw::keeps_unattached_aura(g, id) {
            return Err("an Aura that stays unattached other than bestowed".into());
        }
        let n = shields(g, id);
        if n > 0 {
            m.insert("regeneration_shields".into(), json!(n));
        }
        // Static regeneration is exported on its source (a permanent); from anywhere else
        // it isn't.
        if g.statics.replacements.iter().any(|(s, _, _, _, d)| {
            matches!(d.action, ReplacementAction::Regenerate)
                && (g.obj(*s).zone != Zone::Battlefield || g.obj(*s).phased_out)
        }) {
            return Err("static regeneration from outside the battlefield".into());
        }
        if g.restricted_obj(id, |r| match r {
            Restriction::CantBeRegenerated(f) => Some(f),
            _ => None,
        }) {
            m.insert("cant_be_regenerated".into(), json!(true));
        }
        if let Some(t) = o.attached_to {
            m.insert(
                "attached_to".into(),
                match t {
                    Entity::Object(h) => json!({"object": h.0}),
                    Entity::Player(p) => json!({"player": p.0}),
                },
            );
            if c.has_subtype("Aura") {
                let ctx = Ctx::new(Some(id), o.controller);
                // An Aura attached to a card in another zone ("enchant creature card in a
                // graveyard", Animate Dead): legal in that zone, as the engine judges it.
                let card_zone = match t {
                    Entity::Object(h) if g.is_live(h) && g.obj(h).zone != Zone::Battlefield => {
                        Some(zone_name(g.obj(h).zone))
                    }
                    _ => None,
                };
                let legal = match t {
                    Entity::Object(h) => crate::attach::enchants_object(g, id, h),
                    Entity::Player(p) => crate::attach::enchant_player(c)
                        .is_some_and(|pf| g.player_filter_matches(&pf, p, &ctx)),
                };
                // "and other applicable effects" (303.4c): "can't be enchanted [by other
                // Auras]" and the like, as the engine evaluates them.
                let legal = legal
                    && (o.is_creature()
                        || c.is(CardType::Battle)
                        || crate::attach::legal_aura_attachment(g, id, t));
                let enchant = match (t, legal) {
                    (_, true) if card_zone.is_some() => {
                        json!({"card_in_zone": {"zone": card_zone, "filter": {}}})
                    }
                    (Entity::Player(_), true) => json!({"player": "any"}),
                    (_, true) => json!({"permanent": {}}),
                    (_, false) => json!({"permanent": {"name": "(engine: can't enchant this)"}}),
                };
                m.insert("enchant".into(), enchant);
            }
        } else if c.has_subtype("Aura") {
            m.insert("enchant".into(), json!({"permanent": {}}));
        }
        // An Equipment's own restriction ("Equip only to a creature with toughness 4 or
        // greater", "can't be equipped"): the reference knows only 301.5c.
        if let Some(Entity::Object(h)) = o.attached_to {
            let attachment_kinds = ["Aura", "Equipment", "Fortification"]
                .iter()
                .filter(|k| c.has_subtype(k))
                .count();
            if attachment_kinds == 1
                && c.has_subtype("Equipment")
                && !o.is_creature()
                && g.is_live(h)
                && g.obj(h).zone == Zone::Battlefield
                && g.obj(h).is_creature()
                && !crate::attach::legal_attachment(g, id, Entity::Object(h))
                && !crate::kw::protection::prevents_attachment(g, h, id)
            {
                return Err(format!(
                    "Equipment attached to a creature its own restriction excludes ({})",
                    c.name
                ));
            }
        }
        if has_kw(o, KeywordKind::Reconfigure) {
            m.insert("reconfigure".into(), json!(true));
        }
        // Protections, as far as attachments go.
        let attached_here: Vec<ObjectId> = g
            .permanent_ids()
            .into_iter()
            .filter(|x| g.obj(*x).attached_to == Some(Entity::Object(id)))
            .collect();
        let mut prots = Vec::new();
        for k in c.abilities.iter().filter_map(|a| a.keyword()) {
            if k.kind != KeywordKind::Protection {
                continue;
            }
            match k.filter.as_ref().and_then(protection_quality) {
                Some(p) => prots.push(p),
                None => {
                    // Only what's attached matters: an untranslated quality that none of
                    // them has is left out.
                    let ctx = Ctx::new(Some(id), o.controller);
                    if attached_here
                        .iter()
                        .any(|x| k.filter.as_ref().is_none_or(|f| g.matches(*x, f, &ctx)))
                    {
                        return Err("untranslated protection from something attached to it".into());
                    }
                }
            }
        }
        // A protection whose effect doesn't remove what's attached (CR 702.16n, 702.16p):
        // the reference would unattach it.
        let ctx = Ctx::new(Some(id), o.controller);
        for x in &attached_here {
            let quality_matches = c
                .abilities
                .iter()
                .filter_map(|a| a.keyword())
                .filter(|k| k.kind == KeywordKind::Protection)
                .any(|k| k.filter.as_ref().is_none_or(|f| g.matches(*x, f, &ctx)));
            if quality_matches && !crate::kw::protection::prevents_attachment(g, id, *x) {
                return Err("protection that doesn't remove what's attached".into());
            }
        }
        if !prots.is_empty() {
            m.insert("protections".into(), J::Array(prots));
        }
        let limits = crate::custom::counter_limits(g, id);
        if !limits.is_empty() {
            let ml: BTreeMap<String, u32> = limits
                .into_iter()
                .map(|(k, n)| (k.to_string(), n))
                .collect();
            m.insert("max_counters".into(), json!(ml));
        }
        if c.is(CardType::Battle) {
            if let Some(p) = crate::battle::protector(g, id) {
                m.insert("protector".into(), json!(p.0));
            }
        }
        let attacked = g.combat.as_ref().is_some_and(|cb| {
            cb.attackers
                .iter()
                .any(|a| a.target == Some(Entity::Object(id)))
        });
        let attacking = g
            .combat
            .as_ref()
            .is_some_and(|cb| cb.attackers.iter().any(|a| a.id == id));
        let blocking = g
            .combat
            .as_ref()
            .is_some_and(|cb| cb.blockers.iter().any(|b| b.id == id));
        if attacked || attacking || blocking {
            m.insert(
                "combat".into(),
                json!({"attacking": attacking, "blocking": blocking, "attacked": attacked}),
            );
        }
        if has_kw(o, KeywordKind::SpaceSculptor) {
            m.insert("space_sculptor".into(), json!(true));
        }
        if let Some(s) = &o.sector {
            m.insert("sector".into(), json!(s.to_lowercase()));
        }
        if has_kw(o, KeywordKind::StartYourEngines) {
            m.insert("start_your_engines".into(), json!(true));
        }
        Ok(())
    }
}

/// "If you would lose the game, instead [instructions]" (CR 614, 104.3; Lich's Mirror,
/// Exquisite Archangel, The Golden Throne, Stunning Reversal) in the reference's terms, or
/// why it has none.
fn loss_instructions(d: &ReplacementDef) -> Result<Vec<J>, String> {
    if !matches!(d.event, ReplacementEvent::LoseGame(PlayerFilter::You)) {
        return Err("a loss replacement for another player".into());
    }
    if d.optional {
        return Err("an optional loss replacement".into());
    }
    let ReplacementAction::Instead(e) = &d.action else {
        return Err("a loss replacement that isn't \"instead\"".into());
    };
    let parts: Vec<&Effect> = match e.as_ref() {
        Effect::Seq(v) => v.iter().collect(),
        one => vec![one],
    };
    let mut out = Vec::new();
    for p in parts {
        out.push(match p {
            Effect::ShuffleIntoLibrary {
                what,
                library: PlayerRef::You,
            } => {
                let groups: Vec<&Sel> = match what {
                    Sel::Union(v) => v.iter().collect(),
                    one => vec![one],
                };
                let (mut hand, mut graveyard, mut permanents) = (false, false, false);
                for g in groups {
                    let Sel::All(Filter::And(v)) = g else {
                        return Err("a shuffle of other cards".into());
                    };
                    if !v.iter().any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You))) {
                        return Err("a shuffle of cards others own".into());
                    }
                    let rest: Vec<&Filter> = v
                        .iter()
                        .filter(|x| !matches!(x, Filter::OwnedBy(PlayerRel::You)))
                        .collect();
                    if rest.iter().all(|x| matches!(x, Filter::Permanent)) {
                        permanents = true;
                    } else if matches!(rest.as_slice(), [Filter::InZone(ZoneKind::Hand)]) {
                        hand = true;
                    } else if matches!(rest.as_slice(), [Filter::InZone(ZoneKind::Graveyard)]) {
                        graveyard = true;
                    } else {
                        return Err("a shuffle of other cards".into());
                    }
                }
                json!({"kind": "shuffle_into_library", "hand": hand, "graveyard": graveyard, "permanents": permanents})
            }
            Effect::Draw {
                who: PlayerRef::You,
                n: Value::Const(n),
            } => json!({"kind": "draw", "cards": n}),
            Effect::SetLife {
                who: PlayerRef::You,
                n: Value::Const(n),
            } => json!({"kind": "life_becomes", "life": n}),
            Effect::SetLife {
                who: PlayerRef::You,
                n: Value::StartingLife,
            } => json!({"kind": "life_becomes_starting"}),
            Effect::Exile {
                what: Sel::This,
                face_down: false,
                ..
            } => json!({"kind": "exile_source"}),
            other => return Err(format!("loss replacement: {}", variant_name(other))),
        });
    }
    Ok(out)
}

fn dying_additional(sources: &Filter, cause: Option<&TriggerCond>) -> bool {
    let src_ok = match sources {
        Filter::And(v) => {
            v.len() == 2
                && v.iter().any(|f| matches!(f, Filter::Permanent))
                && v.iter()
                    .any(|f| matches!(f, Filter::ControlledBy(PlayerRel::You)))
        }
        _ => false,
    };
    let cause_ok = matches!(cause, Some(TriggerCond::Dies(f)) if matches!(f, Filter::Type(CardType::Creature)));
    src_ok && cause_ok
}

/// An additional-trigger effect whose cause can't happen during the settle loop (nothing
/// enters the battlefield, is cast or attacks there).
fn additional_irrelevant(cause: Option<&TriggerCond>) -> bool {
    matches!(
        cause,
        Some(
            TriggerCond::EntersBattlefield(_)
                | TriggerCond::CastSpell { .. }
                | TriggerCond::Attacks(_)
                | TriggerCond::BeginningOf { .. }
        )
    )
}

/// Removes "you control" (and "permanent") from the filter of the permanents whose abilities
/// an additional-trigger effect applies to: the reference's `permanents` are those the
/// static's controller controls.
fn yours_only(f: &Filter) -> Result<Filter, String> {
    match f {
        Filter::And(v) => {
            if !v
                .iter()
                .any(|x| matches!(x, Filter::ControlledBy(PlayerRel::You)))
            {
                return Err("abilities of permanents others control".into());
            }
            Ok(Filter::And(
                v.iter()
                    .filter(|x| {
                        !matches!(x, Filter::ControlledBy(PlayerRel::You) | Filter::Permanent)
                    })
                    .cloned()
                    .collect(),
            ))
        }
        Filter::Or(v) => Ok(Filter::Or(
            v.iter().map(yours_only).collect::<Result<_, _>>()?,
        )),
        _ => Err("abilities of permanents others control".into()),
    }
}

/// "If [cause] causes a triggered ability of [sources] to trigger, that ability triggers an
/// additional time" (CR 603.2d) in the reference's terms, or why it has none.
fn additional_trigger(sources: &Filter, cause: Option<&TriggerCond>) -> Result<J, String> {
    let cause = match cause {
        None => json!({"kind": "any"}),
        Some(TriggerCond::Dies(f)) => json!({"kind": "dying", "filter": filter_why(f)?}),
        Some(TriggerCond::LeavesBattlefield(f)) => {
            json!({"kind": "entering_or_leaving", "filter": filter_why(f)?})
        }
        // "A [filter] entering or leaving the battlefield" (Gandalf the White): only
        // leaving happens in the settle loop.
        Some(TriggerCond::AnyOf(v))
            if v.iter().all(|x| {
                matches!(
                    x,
                    TriggerCond::EntersBattlefield(_) | TriggerCond::LeavesBattlefield(_)
                )
            }) =>
        {
            let leaving: Vec<J> = v
                .iter()
                .filter_map(|x| match x {
                    TriggerCond::LeavesBattlefield(f) => Some(filter_why(f).map(J::Object)),
                    _ => None,
                })
                .collect::<Result<_, _>>()?;
            if leaving.is_empty() {
                return Err("entering only".into());
            }
            json!({"kind": "entering_or_leaving", "filter": {"any_of": leaving}})
        }
        // Causes that never occur in the settle loop.
        Some(c) if outside_the_loop(c) => json!({"kind": "inert", "event": variant_name(c)}),
        Some(TriggerCond::AnyOf(v)) if !v.is_empty() && v.iter().all(outside_the_loop) => {
            json!({"kind": "inert", "event": "several events outside the loop"})
        }
        Some(c) => return Err(variant_name(c)),
    };
    let abilities_of = match sources {
        // "Equipped creature" (Wizard's Staff).
        Filter::And(v)
            if v.iter().any(|x| matches!(x, Filter::AttachedToSource))
                && v.iter().all(|x| {
                    matches!(
                        x,
                        Filter::AttachedToSource
                            | Filter::Type(CardType::Creature)
                            | Filter::Permanent
                    )
                }) =>
        {
            json!({"kind": "attached"})
        }
        // "This creature or an emblem you own" (The Masamune's granted ability).
        Filter::Or(v)
            if matches!(v.as_slice(), [Filter::Source, Filter::And(e)]
                if e.len() == 2
                    && e.iter().any(|x| matches!(x, Filter::Custom(n) if n == "emblem"))
                    && e.iter().any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You)))) =>
        {
            json!({"kind": "this_or_your_emblems"})
        }
        // "This permanent's triggered abilities" (it's controlled by the static's
        // controller).
        Filter::Source => json!({"kind": "permanents", "filter": {"this": true}}),
        f => json!({"kind": "permanents", "filter": filter_why(&yours_only(f)?)?}),
    };
    Ok(json!({"kind": "additional_trigger", "cause": cause, "abilities_of": abilities_of}))
}

fn protection_quality(f: &Filter) -> Option<J> {
    Some(match f {
        Filter::Any => json!("everything"),
        Filter::Color(c) => json!({"color": color(*c)}),
        Filter::Type(t) => json!({"card_type": card_type(*t)?}),
        Filter::Subtype(s) => json!({"subtype": s.to_string()}),
        _ => return None,
    })
}

/// A player relation in the reference's terms.
fn rel(r: &PlayerRel) -> Option<&'static str> {
    Some(match r {
        PlayerRel::You => "you",
        PlayerRel::Opponent => "opponent",
        PlayerRel::Any => "any",
        PlayerRel::NotYou => "not_you",
        _ => return None,
    })
}

thread_local! {
    /// The choices of the ability being translated ("the chosen type", "the chosen
    /// color"), which its filters are given with.
    static CHOICES: RefCell<Option<Choices>> = const { RefCell::new(None) };
}

/// Runs `f` with the choices of the ability with context `ctx` (CR 607.2) for filters.
fn with_choices<R>(g: &Game, ctx: &Ctx, f: impl FnOnce() -> R) -> R {
    let ch = g.source_choices(ctx).cloned();
    let old = CHOICES.with(|c| c.replace(ch));
    let r = f();
    CHOICES.with(|c| *c.borrow_mut() = old);
    r
}

/// An engine filter as the reference's permanent filter, if it has the same meaning there,
/// or the first part that has no translation.
fn filter_why(f: &Filter) -> Result<Map<String, J>, String> {
    let mut m = Map::new();
    add_filter(f, &mut m)?;
    Ok(m)
}

/// The name of an enum variant, from its `Debug` form.
fn variant_name<T: std::fmt::Debug>(x: &T) -> String {
    let d = format!("{x:?}");
    d.split(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or("")
        .to_string()
}

/// A range for `cmp` against a constant (`None` for "not equal").
fn range_of(cmp: Cmp, n: i64) -> Option<(Option<i64>, Option<i64>)> {
    Some(match cmp {
        Cmp::Eq => (Some(n), Some(n)),
        Cmp::Le => (None, Some(n)),
        Cmp::Lt => (None, Some(n - 1)),
        Cmp::Ge => (Some(n), None),
        Cmp::Gt => (Some(n + 1), None),
        Cmp::Ne => return None,
    })
}

fn range_json(cmp: Cmp, v: &Value) -> Result<J, String> {
    let Value::Const(n) = v else {
        return Err(format!("a comparison with {}", variant_name(v)));
    };
    let (lo, hi) = range_of(cmp, *n as i64).ok_or("a \"not equal\" comparison")?;
    Ok(json!({"at_least": lo, "at_most": hi}))
}

fn add_filter(f: &Filter, m: &mut Map<String, J>) -> Result<(), String> {
    fn push(m: &mut Map<String, J>, key: &str, v: J) -> Result<(), String> {
        match m.get_mut(key) {
            Some(J::Array(a)) => {
                // Two "any of" lists in one conjunction aren't expressible.
                if !a.is_empty() {
                    return Err(format!("two {key} in one filter"));
                }
                a.push(v);
            }
            _ => {
                m.insert(key.into(), json!([v]));
            }
        }
        Ok(())
    }
    fn set(m: &mut Map<String, J>, key: &str, v: J) -> Result<(), String> {
        if m.contains_key(key) {
            return Err(format!("two {key} in one filter"));
        }
        m.insert(key.into(), v);
        Ok(())
    }
    match f {
        Filter::Any | Filter::Permanent => Ok(()),
        Filter::And(v) => v.iter().try_for_each(|x| add_filter(x, m)),
        Filter::Or(v) if !v.is_empty() && v.iter().all(|x| matches!(x, Filter::Type(_))) => {
            let ts: Option<Vec<&str>> = v
                .iter()
                .map(|x| match x {
                    Filter::Type(t) => card_type(*t),
                    _ => None,
                })
                .collect();
            let ts = ts.ok_or("a card type with no translation")?;
            set(m, "types", json!(ts))
        }
        Filter::Or(v) if !v.is_empty() && v.iter().all(|x| matches!(x, Filter::Subtype(_))) => {
            let ss: Vec<String> = v
                .iter()
                .filter_map(|x| match x {
                    Filter::Subtype(s) => Some(s.to_string()),
                    _ => None,
                })
                .collect();
            set(m, "subtypes", json!(ss))
        }
        // "A legendary permanent or an artifact": at least one of these too.
        Filter::Or(v) if !v.is_empty() => {
            let parts: Result<Vec<J>, String> =
                v.iter().map(|x| filter_why(x).map(J::Object)).collect();
            set(m, "any_of", J::Array(parts?))
        }
        Filter::Type(t) => match card_type(*t) {
            Some(n) => push(m, "types", json!(n)),
            None => Err(format!("card type {t:?}")),
        },
        Filter::Subtype(s) => push(m, "subtypes", json!(s.to_string())),
        Filter::Supertype(s) => match supertype(*s) {
            Some(n) => {
                let e = m.entry("supertypes").or_insert(json!([]));
                if let J::Array(a) = e {
                    a.push(json!(n));
                }
                Ok(())
            }
            None => Err(format!("supertype {s:?}")),
        },
        Filter::Color(c) => push(m, "colors", json!(color(*c))),
        // Colorless: none of the five colors.
        Filter::Colorless => {
            let e = m.entry("not_colors").or_insert(json!([]));
            if let J::Array(a) = e {
                for c in ["white", "blue", "black", "red", "green"] {
                    a.push(json!(c));
                }
            }
            Ok(())
        }
        Filter::Not(inner) => match inner.as_ref() {
            Filter::Color(c) => {
                let e = m.entry("not_colors").or_insert(json!([]));
                if let J::Array(a) = e {
                    a.push(json!(color(*c)));
                }
                Ok(())
            }
            Filter::Token => set(m, "token", json!(false)),
            Filter::Source => set(m, "this", json!(false)),
            Filter::HasCounter(Some(k)) => set(m, "without_counter", json!(k.to_string())),
            other => Err(format!("not {}", variant_name(other))),
        },
        Filter::Token => set(m, "token", json!(true)),
        Filter::Card => set(m, "token", json!(false)),
        Filter::Named(n) => set(m, "name", json!(n.to_string())),
        Filter::ControlledBy(r) => match rel(r) {
            Some(x) => set(m, "controller", json!(x)),
            None => Err(format!("controlled by {r:?}")),
        },
        Filter::OwnedBy(r) => match rel(r) {
            Some(x) => set(m, "owner", json!(x)),
            None => Err(format!("owned by {r:?}")),
        },
        Filter::Source => set(m, "this", json!(true)),
        Filter::Other => set(m, "this", json!(false)),
        Filter::Power(cmp, v) => set(m, "power", range_json(*cmp, v)?),
        Filter::Toughness(cmp, v) => set(m, "toughness", range_json(*cmp, v)?),
        Filter::HasCounter(Some(k)) => set(m, "with_counter", json!(k.to_string())),
        Filter::CounterCount(Some(k), cmp, v) => {
            let mut r = range_json(*cmp, v)?;
            r["kind"] = json!(k.to_string());
            set(m, "counter_count", r)
        }
        Filter::HasKeyword(k) => {
            let e = m.entry("keywords").or_insert(json!([]));
            if let J::Array(a) = e {
                a.push(json!(k.name().to_lowercase()));
            }
            Ok(())
        }
        // "The chosen type" / "the chosen color" (CR 607.2): what was chosen; nothing if
        // nothing was (CR 607.5a).
        Filter::ChosenType | Filter::ChosenColor => {
            let chosen = CHOICES.with(|c| {
                c.borrow().as_ref().and_then(|ch| match f {
                    Filter::ChosenType => ch
                        .creature_type
                        .clone()
                        .or(ch.basic_land_type.clone())
                        .map(Filter::Subtype),
                    _ => ch.color.map(Filter::Color),
                })
            });
            match chosen {
                Some(x) => add_filter(&x, m),
                None => set(m, "name", json!("(engine: nothing was chosen)")),
            }
        }
        Filter::Attacking => set(m, "attacking", json!(true)),
        Filter::Blocking => set(m, "blocking", json!(true)),
        Filter::DealtDamageThisTurnBy(sel) => match sel.as_ref() {
            Sel::This => set(m, "dealt_damage_by", json!("this")),
            Sel::AttachedTo => set(m, "dealt_damage_by", json!("attached")),
            other => Err(format!("dealt damage this turn by {}", variant_name(other))),
        },
        other => Err(variant_name(other)),
    }
}

/// Whether a condition reads the trigger event or the ability's own context (what
/// triggered it, values it recorded): it can't be given as one value for the state.
fn about_the_event<T: std::fmt::Debug>(c: &T) -> bool {
    // Named custom conditions are opaque ("the event's player is the chosen player").
    let d = format!("{c:?}").to_lowercase();
    [
        "trigger", "event", "var(", "prev", "linked", "noted", "chose", "cost", "wascast",
        "castfrom", "mover", "lki", "custom(",
    ]
    .iter()
    .any(|w| d.contains(w))
}

/// A triggered ability (`a`, `t`) of `src` in the reference's terms: one entry for each of
/// its trigger events (a chapter ability with several chapter numbers), or why it has no
/// translation. An intervening "if" clause (CR 603.4) and a condition of the trigger
/// event that don't read the event are given as the engine evaluates them now.
fn trigger_json(
    g: &Game,
    src: ObjectId,
    ctl: PlayerId,
    a: &AbilityDef,
    t: &TriggeredAbility,
    zones: J,
) -> Result<Vec<J>, String> {
    if t.limit.is_some() {
        return Err("triggers only once (or N times) [each turn]".into());
    }
    let mut ctx = Ctx::new(Some(src), ctl);
    ctx.ability_uid = a.uid;
    ctx.link = a.link;
    let mut iff = true;
    if let Some(c) = &t.intervening_if {
        if about_the_event(c) {
            return Err("intervening \"if\" about the trigger event".into());
        }
        iff = g.eval_cond(c, &ctx);
    }
    let counted = |key: u64| {
        g.obj(src)
            .triggers_this_turn
            .get(&key)
            .copied()
            .unwrap_or(0)
            > 0
    };
    // CR 603.2h: "Do this only once each turn" — once done, it doesn't trigger.
    if t.do_once_per_turn && once_each_turn::taken(g, OnceAction::new(src, a.uid, ctl)) {
        iff = false;
    }
    let (events, cond) = with_choices(g, &ctx, || {
        translate_trigger(g, src, &t.trigger, &a.text.to_lowercase(), &ctx)
    })?;
    Ok(events
        .into_iter()
        .map(|ev| {
            json!({
                "label": label(a),
                "event": ev,
                "intervening_if": iff && cond,
                "once_each_turn": t.once_per_turn,
                "triggered_this_turn": t.once_per_turn && counted(crate::ability_origin::counted_as(a.uid)),
                "zones": zones,
            })
        })
        .collect())
}

/// Trigger events that never happen while state-based actions are checked and triggered
/// abilities are put on the stack: a part of an ability with several trigger conditions
/// that is one of these can be left out.
fn outside_the_loop(t: &TriggerCond) -> bool {
    matches!(
        t,
        TriggerCond::CastSpell { .. }
            | TriggerCond::NthSpellCast { .. }
            | TriggerCond::AbilityActivated { .. }
            | TriggerCond::Attacks(_)
            | TriggerCond::PlayerAttacks(_)
            | TriggerCond::AttacksUnblocked(_)
            | TriggerCond::Blocks(_)
            | TriggerCond::BecomesBlocked(_)
            | TriggerCond::BlocksOrBecomesBlocked(_)
            | TriggerCond::AttacksAlone(_)
            | TriggerCond::BeginningOf { .. }
            | TriggerCond::Draws { .. }
            | TriggerCond::GainsLife { .. }
            | TriggerCond::DealsDamage { .. }
            | TriggerCond::IsDealtDamage { .. }
            | TriggerCond::BecomesTapped(_)
            | TriggerCond::BecomesUntapped(_)
            | TriggerCond::BecomesTarget { .. }
            | TriggerCond::Cycled { .. }
            | TriggerCond::LandPlayed { .. }
            | TriggerCond::TurnedFaceUp(_)
            | TriggerCond::SpellCopied { .. }
    )
}

/// A trigger condition in the reference's vocabulary (several events for a chapter ability
/// with several chapter numbers, or an ability with several trigger conditions), with the
/// value of the conditions of its trigger event that don't read the event; or why it has
/// no translation.
fn translate_trigger(
    g: &Game,
    src: ObjectId,
    t: &TriggerCond,
    text: &str,
    ctx: &Ctx,
) -> Result<(Vec<J>, bool), String> {
    // The engine's `Dies` is "put into a graveyard from the battlefield" with a filter; the
    // reference's `dies` also requires a creature (CR 700.4). Which one the card says.
    let says_dies = text.contains(" dies") || text.contains(" die,") || text.contains(" die ");
    let dies_kind = if says_dies || !text.contains("graveyard") {
        "dies"
    } else {
        "put_into_graveyard_from_battlefield"
    };
    let filter_of = |f: &Filter| -> Result<Map<String, J>, String> {
        // "~ or another [quality]": the source itself matches the quality now (it's a
        // creature for a dies trigger, and its controller is "you").
        if let Filter::Or(v) = f {
            if let [Filter::Source, Filter::And(rest)] = v.as_slice() {
                if rest.iter().any(|x| matches!(x, Filter::Other)) {
                    let rest: Vec<Filter> = rest
                        .iter()
                        .filter(|x| !matches!(x, Filter::Other))
                        .cloned()
                        .collect();
                    let q = Filter::And(rest);
                    if g.matches(src, &q, ctx) {
                        return filter_why(&q);
                    }
                    return Err("\"~ or another\" whose source doesn't have the quality".into());
                }
            }
        }
        filter_why(f)
    };
    let one = |kind: &str, f: &Filter| -> Result<(Vec<J>, bool), String> {
        Ok((vec![json!({"kind": kind, "filter": filter_of(f)?})], true))
    };
    match t {
        TriggerCond::Dies(f) => one(dies_kind, f),
        TriggerCond::LeavesBattlefield(f) => one("leaves_battlefield", f),
        TriggerCond::ZoneChange {
            filter: f,
            from: Some(ZoneKind::Battlefield),
            to: Some(ZoneKind::Graveyard),
        } => one("put_into_graveyard_from_battlefield", f),
        TriggerCond::ZoneChange {
            filter: f,
            from: Some(ZoneKind::Battlefield),
            to: None,
        } => one("leaves_battlefield", f),
        TriggerCond::Sacrificed(f) => one("sacrificed", f),
        TriggerCond::YouSacrifice(f) => {
            let mut m = filter_of(f)?;
            if m.contains_key("controller") {
                return Err("\"you sacrifice\" with a controller".into());
            }
            m.insert("controller".into(), json!("you"));
            Ok((vec![json!({"kind": "sacrificed", "filter": m})], true))
        }
        TriggerCond::PlayerLoses => Ok((
            vec![json!({"kind": "player_loses_game", "player": "any"})],
            true,
        )),
        TriggerCond::BecomesUnattached(Filter::Source) => {
            if g.obj(src).chars.has_subtype("Equipment") {
                Ok((vec![json!({"kind": "becomes_unattached"})], true))
            } else {
                Err("an Aura becoming unattached".into())
            }
        }
        TriggerCond::Custom(name) if name.starts_with("chapter:") => Ok((
            name.trim_start_matches("chapter:")
                .split(',')
                .filter_map(|p| p.trim().parse::<u32>().ok())
                .map(|n| json!({"kind": "chapter", "chapter": n}))
                .collect(),
            true,
        )),
        TriggerCond::State(c) => Ok((
            vec![json!({"kind": "state", "condition": state_condition(c)?})],
            true,
        )),
        // "Whenever one or more [filter] die / leave the battlefield" (CR 603.2c): once
        // for each event in which at least one did.
        TriggerCond::Batched {
            trigger,
            per: BatchPer::Batch,
        } => {
            let (what, f) = match trigger.as_ref() {
                TriggerCond::Dies(f) => (
                    if dies_kind == "dies" {
                        "dies"
                    } else {
                        "put_into_graveyard"
                    },
                    f,
                ),
                TriggerCond::ZoneChange {
                    filter: f,
                    from: Some(ZoneKind::Battlefield),
                    to: Some(ZoneKind::Graveyard),
                } => ("put_into_graveyard", f),
                TriggerCond::LeavesBattlefield(f)
                | TriggerCond::ZoneChange {
                    filter: f,
                    from: Some(ZoneKind::Battlefield),
                    to: None,
                } => ("leaves_battlefield", f),
                other => {
                    return Err(format!("\"one or more\" {}", variant_name(other)));
                }
            };
            Ok((
                vec![json!({"kind": "one_or_more", "what": what, "filter": filter_of(f)?})],
                true,
            ))
        }
        // A condition of the trigger event that doesn't read the event ("while you
        // control ...", "during your turn"): its value now.
        TriggerCond::Where { trigger, cond } => {
            if about_the_event(cond) {
                return Err("a trigger condition about the event".into());
            }
            let (evs, ok) = translate_trigger(g, src, trigger, text, ctx)?;
            Ok((evs, ok && g.eval_cond(cond, ctx)))
        }
        TriggerCond::AnyOf(v) => {
            let mut evs = Vec::new();
            let mut ok = true;
            for part in v {
                if outside_the_loop(part) {
                    continue;
                }
                let (e, c) = translate_trigger(g, src, part, text, ctx)?;
                if !c {
                    // A condition of one part only can't be given for the ability.
                    return Err("a condition of one of several trigger events".into());
                }
                evs.extend(e);
                ok &= c;
            }
            if evs.is_empty() {
                return Err("trigger events outside the settle loop".into());
            }
            Ok((evs, ok))
        }
        TriggerCond::AbilityTriggered { .. } => {
            Err("an ability triggering (603.3b's second part)".into())
        }
        TriggerCond::Custom(n) => Err(format!("trigger {n}")),
        other if outside_the_loop(other) => Err("trigger event outside the settle loop".into()),
        other => Err(format!("trigger {}", variant_name(other))),
    }
}

/// Players a reference quantifier ranges over, for a player reference of a state trigger.
fn players_rel(r: &PlayerRef) -> Result<&'static str, String> {
    Ok(match r {
        PlayerRef::You => "you",
        PlayerRef::EachOpponent => "opponent",
        PlayerRef::EachPlayer => "any",
        PlayerRef::EachOtherPlayer => "not_you",
        other => return Err(format!("players {}", variant_name(other))),
    })
}

/// A player predicate of a state trigger.
fn player_predicate(f: &PlayerFilter) -> Result<J, String> {
    let range = |cmp: &Cmp, v: &Value| -> Result<(J, J), String> {
        let r = range_json(*cmp, v)?;
        Ok((r["at_least"].clone(), r["at_most"].clone()))
    };
    Ok(match f {
        PlayerFilter::Life(cmp, v) => {
            let (lo, hi) = range(cmp, v)?;
            json!({"kind": "life", "at_least": lo, "at_most": hi})
        }
        PlayerFilter::HandSize(cmp, v) => {
            let (lo, hi) = range(cmp, v)?;
            json!({"kind": "cards_in_hand", "at_least": lo, "at_most": hi})
        }
        PlayerFilter::Controls(flt, cmp, v) => {
            let (lo, hi) = range(cmp, v)?;
            let m = filter_why(flt)?;
            if m.contains_key("controller") {
                return Err("\"controls\" with a controller".into());
            }
            json!({"kind": "controls", "filter": m, "at_least": lo, "at_most": hi})
        }
        other => return Err(format!("player {}", variant_name(other))),
    })
}

/// The number of permanents matching `f` on the battlefield, compared (`Compare(Count(f),
/// cmp, n)`, `Exists`, `Not(Exists)`).
fn battlefield_count(f: &Filter, lo: Option<i64>, hi: Option<i64>) -> Result<J, String> {
    if f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
        return Err("a count of objects outside the battlefield".into());
    }
    let mut m = filter_why(f)?;
    // "When you control no [filter]" in its first form (the reference's own words).
    if hi == Some(0) && lo.is_none() && m.get("controller") == Some(&json!("you")) {
        m.remove("controller");
        if !m.contains_key("this") {
            return Ok(json!({"kind": "you_control_no", "filter": m}));
        }
        m.insert("controller".into(), json!("you"));
    }
    // Neither bound means "one or more" for the reference.
    let lo = if lo.is_none() && hi.is_none() {
        Some(1)
    } else {
        lo
    };
    Ok(json!({"kind": "battlefield", "filter": m, "at_least": lo, "at_most": hi}))
}

/// A state trigger's condition (CR 603.8) in the reference's terms, or why it has none.
fn state_condition(c: &Condition) -> Result<J, String> {
    match c {
        Condition::Exists(f) => battlefield_count(f, Some(1), None),
        Condition::Not(inner) => match inner.as_ref() {
            Condition::Exists(f) => battlefield_count(f, None, Some(0)),
            Condition::SelMatches(Sel::This, Filter::HasCounter(Some(k))) => {
                Ok(json!({"kind": "this", "filter": {"without_counter": k.to_string()}}))
            }
            other => Err(format!("state: not {}", variant_name(other))),
        },
        Condition::Compare(Value::Count(f), cmp, Value::Const(n)) => {
            let (lo, hi) = range_of(*cmp, *n as i64).ok_or("state: \"not equal\"")?;
            battlefield_count(f, lo, hi)
        }
        Condition::Compare(Value::CountersOn(s, Some(k)), cmp, Value::Const(n))
            if matches!(s.as_ref(), Sel::This) =>
        {
            let (lo, hi) = range_of(*cmp, *n as i64).ok_or("state: \"not equal\"")?;
            Ok(
                json!({"kind": "this", "filter": {"counter_count": {"kind": k.to_string(), "at_least": lo, "at_most": hi}}}),
            )
        }
        Condition::SelMatches(Sel::This, f) => {
            let m = filter_why(f)?;
            Ok(json!({"kind": "this", "filter": m}))
        }
        Condition::PlayerMatches(r, pf) => {
            let players = players_rel(r)?;
            let predicate = player_predicate(pf)?;
            Ok(json!({"kind": "player", "players": players, "all": false, "predicate": predicate}))
        }
        other => Err(format!("state: {}", variant_name(other))),
    }
}

// ----- test snapshots -----

/// The snapshot directory, if `MTG_SETTLE_SNAPSHOT` is set.
pub fn snapshot_dir() -> Option<&'static std::path::Path> {
    use std::sync::OnceLock;
    static DIR: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        std::env::var_os(SNAPSHOT_ENV)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
    })
    .as_deref()
}

fn write_line(dir: &std::path::Path, line: &J) {
    use std::sync::{Mutex, OnceLock};
    static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let f = FILE.get_or_init(|| {
        std::fs::create_dir_all(dir).ok()?;
        let path = dir.join(format!("settle-{}.jsonl", std::process::id()));
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    });
    if let Some(f) = f {
        if let Ok(mut f) = f.lock() {
            let _ = crate::record_file::write_record(&mut *f, line);
        }
    }
}
