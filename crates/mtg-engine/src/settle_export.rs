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
//! [`Game::settle`] calls the hooks of this module ([`begin`], [`loop_top`], [`after_check`],
//! [`after_state_triggers`], [`after_placement`], [`end`]); they do nothing unless a
//! recording is on: a sink installed on the thread ([`set_sink`], used by the harness's
//! random games) or `MTG_SETTLE_SNAPSHOT=<dir>` ([`SNAPSHOT_ENV`], test runs: every settle
//! of a test that did something is written to `<dir>/settle-<pid>.jsonl`, with the test's
//! name). A record is one settle loop:
//!
//! - `steps`: in order, `{"at": "top", "pending": [...], "state": {...}}` each time the loop
//!   is about to check state-based actions (after the events so far were checked for
//!   triggers; `"skip": reason` instead of `state` when the state can't be expressed in the
//!   reference's vocabulary); `{"at": "check", "performed": bool, "actions": [...]}` after
//!   each check (what it did, read from its events and from the state before it);
//!   `{"at": "state_triggers", "new": [...]}`; `{"at": "place", "placed": [...], "second":
//!   [...]}` after the waiting triggered abilities were put on the stack (`placed`: in the
//!   order they went on it; `second`: those that triggered on one of them triggering and
//!   went on the stack in the second part of CR 603.3b's process, as waiting abilities);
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
    let pending = pending_json(g, &g.pending_triggers);
    let exported = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| export(g)));
    let mut step = Map::new();
    step.insert("at".into(), json!("top"));
    step.insert("pending".into(), J::Array(pending));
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
    with_rec(|r| {
        r.steps
            .push(json!({"at": "state_triggers", "new": pending_json(g, &new)}));
        r.pending_before = orders;
        r.stack_before = stack;
    });
}

/// Called after the waiting triggered abilities were put on the stack.
pub fn after_placement(g: &Game) {
    if !recording() {
        return;
    }
    let from = ACTIVE.with(|a| a.borrow().last().map(|r| r.stack_before).unwrap_or(0));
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
            if crate::triggers::triggers_on_an_ability_triggering(ability) {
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
            continue;
        }
        if o.zone == Zone::Nowhere && *zone != Zone::Nowhere {
            if matches!(
                kind,
                ObjKind::Token | ObjKind::CardCopy | ObjKind::SpellCopy
            ) {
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
        if let Some(n) = pre.shields.get(id) {
            if shields(g, *id) < *n {
                out.push(json!({"a": "regenerated", "object": id.0}));
            }
        }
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
        Variant::Emperor => return Err("Emperor".into()),
        Variant::Vanguard => return Err("Vanguard".into()),
        _ => {}
    }
    if g.config.range_of_influence.is_some() || !g.config.player_ranges.is_empty() {
        return Err("limited range of influence".into());
    }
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
        if teams_used {
            pj.insert("team".into(), json!(p.team));
        }
        pj.insert("left_game".into(), json!(!p.in_game()));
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
    // "If you would lose the game, instead shuffle ... into your library ... and your life
    // total becomes N" (Lich's Mirror) is translated onto its source; other replacement
    // effects on losing the game aren't.
    let mut lose_replacements: BTreeMap<ObjectId, J> = BTreeMap::new();
    for (src, _, _, _, d) in &g.statics.replacements {
        if !matches!(d.event, ReplacementEvent::LoseGame(_)) {
            continue;
        }
        match lose_replacement(d) {
            Some(j) => {
                lose_replacements.insert(*src, j);
            }
            None => return Err("replacement effect on losing the game".into()),
        }
    }
    if g.replacements
        .iter()
        .any(|r| matches!(r.def.event, ReplacementEvent::LoseGame(_)))
    {
        return Err("replacement effect on losing the game".into());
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
            Some(StackKind::Triggered { ability, source }) => (
                trigger_flags(ability).1,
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
        }));
    }
    let pending: Vec<J> = pending_json(g, &g.pending_triggers);
    let variant = json!({
        "two_headed_giant": two_headed,
        "shared_team_turns": g.uses_shared_team_turns(),
        "commander": g.config.variant == Variant::Commander,
        "archenemy": g.config.variant == Variant::Archenemy || g.config.archenemy,
        "planechase": g.config.variant == Variant::Planechase || g.config.planechase,
    });
    let cleanup = g.turn.step == Step::Cleanup && g.turn.stage != Stage::Priority;
    let translated: Vec<J> = tx.translated.iter().map(|(s, l)| json!([s.0, l])).collect();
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
    Ok(json!({
        "zone_replacements": zone_replacements,
        "destroy_replacements": destroy_replacements,
        "umbra_armor": umbra_armor,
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
    }))
}

struct Tx<'a> {
    g: &'a Game,
    /// (source, label) of every translated triggered ability.
    translated: Vec<(ObjectId, String)>,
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
        let functions = on_bf || (o.zone == Zone::Command);
        if functions {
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
                let zone_ok = match t.zone {
                    FunctionZone::Battlefield => on_bf,
                    FunctionZone::Command => o.zone == Zone::Command,
                    _ => false,
                };
                if !zone_ok
                    || t.intervening_if.is_some()
                    || t.once_per_turn
                    || t.do_once_per_turn
                    || t.limit.is_some()
                    || t.is_mana_ability
                {
                    continue;
                }
                let lab = label(a);
                let evs = translate_trigger(g, id, &t.trigger, &a.text.to_lowercase());
                if evs.is_empty() {
                    continue;
                }
                for ev in evs {
                    triggers.push(json!({"label": lab, "event": ev, "intervening_if": true}));
                }
                self.translated.push((id, lab));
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
                        let what = cause
                            .as_deref()
                            .map(|c| format!("{c:?}").chars().take(40).collect::<String>())
                            .unwrap_or_else(|| "any event".into());
                        return Err(format!("other additional-trigger effect: {what}"));
                    }
                }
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
                return Err("bestowed Aura".into());
            }
        }
        if c.is(CardType::Planeswalker)
            && o.loyalty() <= 0
            && crate::game_rules::keeps_zero_loyalty_planeswalker(g, id)
        {
            return Err("planeswalker kept at zero loyalty".into());
        }
        if c.has_subtype("Aura") && crate::kw::keeps_unattached_aura(g, id) {
            return Err("bestowed Aura".into());
        }
        let n = shields(g, id);
        if n > 0 {
            m.insert("regeneration_shields".into(), json!(n));
        }
        if g.statics
            .replacements
            .iter()
            .any(|(_, _, _, _, d)| matches!(d.action, ReplacementAction::Regenerate))
        {
            return Err("static regeneration".into());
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
                let legal = match t {
                    Entity::Object(h) => {
                        if g.is_live(h) && g.obj(h).zone != Zone::Battlefield {
                            return Err("Aura attached to a card outside the battlefield".into());
                        }
                        crate::attach::enchant_filter(c).is_some_and(|f| g.matches(h, &f, &ctx))
                    }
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

/// "If you would lose the game, instead shuffle your hand, your graveyard, and all
/// permanents you own into your library, then draw seven cards and your life total becomes
/// 20." (Lich's Mirror) in the reference's terms; `None` for any other loss replacement.
fn lose_replacement(d: &ReplacementDef) -> Option<J> {
    if !matches!(d.event, ReplacementEvent::LoseGame(PlayerFilter::You)) || d.optional {
        return None;
    }
    let ReplacementAction::Instead(e) = &d.action else {
        return None;
    };
    let Effect::Seq(parts) = e.as_ref() else {
        return None;
    };
    let mut shuffle = false;
    let mut life = None;
    for p in parts {
        match p {
            Effect::ShuffleIntoLibrary {
                library: PlayerRef::You,
                ..
            } => shuffle = true,
            Effect::SetLife {
                who: PlayerRef::You,
                n: Value::Const(n),
            } => life = Some(*n),
            Effect::Draw { .. } => {}
            _ => return None,
        }
    }
    if !shuffle {
        return None;
    }
    Some(json!({"kind": "lose_replacement", "shuffle_into_library": true, "life_becomes": life}))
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

/// An engine filter as the reference's permanent filter, if it has the same meaning there.
fn filter(f: &Filter) -> Option<Map<String, J>> {
    let mut m = Map::new();
    if add_filter(f, &mut m) {
        Some(m)
    } else {
        None
    }
}

fn add_filter(f: &Filter, m: &mut Map<String, J>) -> bool {
    fn push(m: &mut Map<String, J>, key: &str, v: J) -> bool {
        match m.get_mut(key) {
            Some(J::Array(a)) => {
                // Two "any of" lists in one conjunction aren't expressible.
                if !a.is_empty() {
                    return false;
                }
                a.push(v);
            }
            _ => {
                m.insert(key.into(), json!([v]));
            }
        }
        true
    }
    fn set(m: &mut Map<String, J>, key: &str, v: J) -> bool {
        if m.contains_key(key) {
            return false;
        }
        m.insert(key.into(), v);
        true
    }
    match f {
        Filter::Any | Filter::Permanent => true,
        Filter::And(v) => v.iter().all(|x| add_filter(x, m)),
        Filter::Or(v) if !v.is_empty() && v.iter().all(|x| matches!(x, Filter::Type(_))) => {
            if m.contains_key("types") {
                return false;
            }
            let ts: Option<Vec<&str>> = v
                .iter()
                .map(|x| match x {
                    Filter::Type(t) => card_type(*t),
                    _ => None,
                })
                .collect();
            match ts {
                Some(ts) => {
                    m.insert("types".into(), json!(ts));
                    true
                }
                None => false,
            }
        }
        Filter::Or(v) if !v.is_empty() && v.iter().all(|x| matches!(x, Filter::Subtype(_))) => {
            if m.contains_key("subtypes") {
                return false;
            }
            let ss: Vec<String> = v
                .iter()
                .filter_map(|x| match x {
                    Filter::Subtype(s) => Some(s.to_string()),
                    _ => None,
                })
                .collect();
            m.insert("subtypes".into(), json!(ss));
            true
        }
        Filter::Type(t) => match card_type(*t) {
            Some(n) => push(m, "types", json!(n)),
            None => false,
        },
        Filter::Subtype(s) => push(m, "subtypes", json!(s.to_string())),
        Filter::Supertype(s) => match supertype(*s) {
            Some(n) => {
                let e = m.entry("supertypes").or_insert(json!([]));
                if let J::Array(a) = e {
                    a.push(json!(n));
                }
                true
            }
            None => false,
        },
        Filter::Color(c) => push(m, "colors", json!(color(*c))),
        Filter::Not(inner) => match inner.as_ref() {
            Filter::Color(c) => {
                let e = m.entry("not_colors").or_insert(json!([]));
                if let J::Array(a) = e {
                    a.push(json!(color(*c)));
                }
                true
            }
            Filter::Token => set(m, "token", json!(false)),
            Filter::Source => set(m, "this", json!(false)),
            Filter::HasCounter(Some(k)) => set(m, "without_counter", json!(k.to_string())),
            _ => false,
        },
        Filter::Token => set(m, "token", json!(true)),
        Filter::Card => set(m, "token", json!(false)),
        Filter::Named(n) => set(m, "name", json!(n.to_string())),
        Filter::ControlledBy(r) => match rel(r) {
            Some(x) => set(m, "controller", json!(x)),
            None => false,
        },
        Filter::OwnedBy(r) => match rel(r) {
            Some(x) => set(m, "owner", json!(x)),
            None => false,
        },
        Filter::Source => set(m, "this", json!(true)),
        Filter::Other => set(m, "this", json!(false)),
        _ => false,
    }
}

/// A trigger condition in the reference's vocabulary (several for a chapter ability with
/// several chapter numbers); empty if it has no translation.
fn translate_trigger(g: &Game, src: ObjectId, t: &TriggerCond, text: &str) -> Vec<J> {
    // The engine's `Dies` is "put into a graveyard from the battlefield" with a filter; the
    // reference's `dies` also requires a creature (CR 700.4). Which one the card says.
    let says_dies = text.contains(" dies") || text.contains(" die,") || text.contains(" die ");
    let dies_kind = if says_dies || !text.contains("graveyard") {
        "dies"
    } else {
        "put_into_graveyard_from_battlefield"
    };
    let one = |kind: &str, f: &Filter| -> Vec<J> {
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
                    let ctx = Ctx::new(Some(src), g.obj(src).controller);
                    if g.matches(src, &q, &ctx) {
                        if let Some(m) = filter(&q) {
                            return vec![json!({"kind": kind, "filter": m})];
                        }
                    }
                    return Vec::new();
                }
            }
        }
        match filter(f) {
            Some(m) => vec![json!({"kind": kind, "filter": m})],
            None => Vec::new(),
        }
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
            let mut m = match filter(f) {
                Some(m) => m,
                None => return Vec::new(),
            };
            if m.contains_key("controller") {
                return Vec::new();
            }
            m.insert("controller".into(), json!("you"));
            vec![json!({"kind": "sacrificed", "filter": m})]
        }
        TriggerCond::PlayerLoses => vec![json!({"kind": "player_loses_game", "player": "any"})],
        TriggerCond::BecomesUnattached(Filter::Source) => {
            let o = g.obj(src);
            if o.chars.has_subtype("Equipment") {
                vec![json!({"kind": "becomes_unattached"})]
            } else {
                Vec::new()
            }
        }
        TriggerCond::Custom(name) if name.starts_with("chapter:") => name
            .trim_start_matches("chapter:")
            .split(',')
            .filter_map(|p| p.trim().parse::<u32>().ok())
            .map(|n| json!({"kind": "chapter", "chapter": n}))
            .collect(),
        TriggerCond::State(c) => match state_condition(c) {
            Some(sc) => vec![json!({"kind": "state", "condition": sc})],
            None => Vec::new(),
        },
        _ => Vec::new(),
    }
}

fn state_condition(c: &Condition) -> Option<J> {
    match c {
        Condition::Not(inner) => match inner.as_ref() {
            Condition::Exists(f) => {
                let mut m = filter(f)?;
                if m.remove("controller") != Some(json!("you")) || m.contains_key("this") {
                    return None;
                }
                Some(json!({"kind": "you_control_no", "filter": m}))
            }
            _ => None,
        },
        _ => None,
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
