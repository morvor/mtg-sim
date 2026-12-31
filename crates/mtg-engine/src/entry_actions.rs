//! What replacement effects that modify how permanents enter the battlefield have players do
//! besides modifying the entry: "As this creature enters, sacrifice any number of
//! creatures", "you may return a nonland permanent you control to its owner's hand", "exile
//! any number of creature cards from your graveyard", "remove all counters from all
//! permanents" (CR 614.1c, 614.12a, 702.82a); and what those that replace the entry have them
//! do instead: "If this land would enter, sacrifice two untapped lands instead. If you do, put
//! this land onto the battlefield. If you don't, put it into its owner's graveyard."
//!
//! Applying a replacement effect isn't performing what it says: it modifies the
//! instructions about to be carried out. So how the permanents of one move enter is worked
//! out in full, every choice made, while every other object is still where it is; what
//! those effects say to do is recorded ([`ZoneState::entry_actions`]) and done, all of it
//! together, as the permanents enter (register `entries-worked-out-before-anything-moves`).
//! A Corpsejack Menace devoured by Thromok the Insatiable still doubles its counters, and a
//! Golgari Grave-Troll entering with a Sutured Ghoul counts the cards the Ghoul exiles.
//!
//! While such an effect is being applied ([`ZoneState::recording_entry`]) the primitives
//! that move objects, turn them face down or remove their counters record what they'd do and
//! answer as though it were done ("each card exiled this way"). An object or a counter used
//! so is claimed: no other effect of these entries can use it (CR 614.13a; Thief of Blood's
//! ruling, 2015-11-04). Where the instructions that replace an object's entering put that
//! object is what becomes of its entering ([`instead_of_entering`]), and the rest waits like
//! what the "as this enters" effects have players do, whether or not anything else enters
//! with it: Land Equilibrium, applied after Heart of Yavimaya's own effect, still counts the
//! Forest that will be sacrificed for it.
//!
//! What a permanent whose entry was replaced by something else would have had done as it
//! entered isn't done: the event it was part of never happens (CR 614.6).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::{MoveEv, ReplEvent};
use crate::types::*;
use crate::zones::{Instead, ZoneState};

/// Something to be done as the objects of a move enter the battlefield.
#[derive(Clone, Debug)]
pub struct EntryAction {
    /// The entering object whose replacement effect said so.
    pub entering: ObjectId,
    /// Whether that effect replaces its entering: this is then done whatever becomes of the
    /// object ("If you don't, put it into its owner's graveyard").
    pub instead: bool,
    pub act: EntryAct,
}

/// The replacement effect being applied to an object's entering, whose instructions are
/// recorded.
#[derive(Clone, Debug)]
pub struct EntryRecording {
    /// The object.
    pub entering: ObjectId,
    /// Whether the effect replaces its entering ("... instead").
    pub instead: bool,
    /// Where that effect's instructions have put the object.
    put: Option<Box<MoveEv>>,
}

#[derive(Clone, Debug)]
pub enum EntryAct {
    /// `by` sacrifices a permanent.
    Sacrifice {
        obj: ObjectId,
        by: PlayerId,
    },
    /// A player discards a card. `cause`: the player whose spell or ability has them do it;
    /// `set_aside`: as for [`Game::discard_set_aside`].
    Discard {
        m: Box<MoveEv>,
        cause: Option<PlayerId>,
        set_aside: bool,
    },
    /// An object is exiled, returned to a hand, put into a graveyard, ...
    Move(Box<MoveEv>),
    RemoveCounters {
        target: Entity,
        kind: CounterKind,
        n: u32,
        by: Option<PlayerId>,
    },
    TurnFaceDown(ObjectId),
    /// An instruction with nothing left to choose that nothing else in these entries
    /// depends on.
    Effect(Box<Ctx>, Effect),
}

impl EntryRecording {
    /// For an "as this enters" effect of `entering`.
    pub(crate) fn as_it_enters(entering: ObjectId) -> EntryRecording {
        EntryRecording {
            entering,
            instead: false,
            put: None,
        }
    }
}

/// Whether what the effect being applied has players do is recorded.
pub(crate) fn recording(g: &Game) -> bool {
    g.zones.recording_entry.is_some()
}

/// Records what the effect being applied to an object's entering has done.
fn record(g: &mut Game, acts: impl IntoIterator<Item = EntryAct>) {
    let Some(r) = &g.zones.recording_entry else {
        return;
    };
    let (entering, instead) = (r.entering, r.instead);
    g.zones
        .entry_actions
        .extend(acts.into_iter().map(|act| EntryAction {
            entering,
            instead,
            act,
        }));
}

/// Applies an effect that replaces the entering of `m`'s object ("If this land would enter,
/// sacrifice two untapped lands instead. If you do, put this land onto the battlefield. If
/// you don't, put it into its owner's graveyard.") and returns what becomes of that event.
///
/// Its choices are made now, in the order the effects of the objects entering together are
/// applied, and what it has players do is recorded like what an "as this enters" effect
/// does: an effect applied after this one still sees everything where it is (Land
/// Equilibrium counts the Forest to be sacrificed for Heart of Yavimaya). An object it puts
/// onto the battlefield after all is still entering, along with the others of its move and as
/// the one the original instruction puts there (CR 614.6; register
/// `replaced-entry-is-the-entry-as-modified`), with what it keeps of how it was to enter
/// ([`crate::replacement::EtbInfo::put_there_instead`]).
pub(crate) fn instead_of_entering(g: &mut Game, mut m: MoveEv, instead: Instead) -> Vec<ReplEvent> {
    let you = instead.ctx.controller;
    let outer = g.zones.recording_entry.replace(EntryRecording {
        entering: m.obj,
        instead: true,
        put: None,
    });
    g.do_instead(instead, false);
    let applying = std::mem::replace(&mut g.zones.recording_entry, outer);
    match applying.and_then(|r| r.put) {
        Some(put) if put.to == Zone::Battlefield => {
            m.etb = m.etb.put_there_instead(put.etb, you);
            vec![ReplEvent::Move(m)]
        }
        Some(put) => vec![ReplEvent::Move(*put)],
        None => vec![],
    }
}

/// Whether the events `finals` put `obj` onto the battlefield.
pub(crate) fn enters(finals: &[(usize, ReplEvent)], obj: ObjectId) -> bool {
    finals
        .iter()
        .any(|(_, e)| matches!(e, ReplEvent::Move(m) if m.to == Zone::Battlefield && m.obj == obj))
}

/// How `obj` enters has been worked out: it doesn't. Nothing is done or paid as it enters
/// (CR 614.6), so what that would have used is there for the objects entering with it.
pub(crate) fn doesnt_enter(g: &mut Game, obj: ObjectId) {
    g.zones
        .entry_actions
        .retain(|a| a.instead || a.entering != obj);
    g.zones.entry_payments.retain(|p| p.ctx.source != Some(obj));
}

impl ZoneState {
    /// Whether `id` is to be sacrificed, discarded, exiled, ... as the objects of the move
    /// being worked out enter.
    pub(crate) fn claimed_by_entry(&self, id: ObjectId) -> bool {
        self.entry_actions.iter().any(|a| match &a.act {
            EntryAct::Sacrifice { obj, .. } => *obj == id,
            EntryAct::Discard { m, .. } => m.obj == id,
            EntryAct::Move(m) => m.obj == id,
            _ => false,
        })
    }

    /// Takes out the recorded actions that move objects, for the application of an effect
    /// that moves none itself: it can choose those objects ([`Self::claimed_by_entry`]).
    /// The counters to be removed stay recorded, as it can't remove them too.
    pub(crate) fn hide_claimed_objects(&mut self) -> Vec<EntryAction> {
        let (moving, rest) = std::mem::take(&mut self.entry_actions)
            .into_iter()
            .partition(|a| {
                matches!(
                    a.act,
                    EntryAct::Sacrifice { .. } | EntryAct::Discard { .. } | EntryAct::Move(_)
                )
            });
        self.entry_actions = rest;
        moving
    }

    /// How many counters are to be removed from `target` as those objects enter.
    fn claimed_counters(&self, target: Entity, of: Option<&str>) -> u32 {
        self.entry_actions
            .iter()
            .map(|a| match &a.act {
                EntryAct::RemoveCounters {
                    target: t, kind, n, ..
                } if *t == target && of.is_none_or(|k| k == kind.as_str()) => *n,
                _ => 0,
            })
            .sum()
    }
}

/// Permanents sacrificed while an effect is applied to how an object enters: recorded, and
/// answered as [`Game::sacrifice_simultaneously`] does (old object, new object: itself).
pub(crate) fn sacrificed(
    g: &mut Game,
    what: &[(ObjectId, PlayerId)],
) -> Option<Vec<(ObjectId, ObjectId)>> {
    if !recording(g) {
        return None;
    }
    let ok: Vec<(ObjectId, PlayerId)> = what
        .iter()
        .copied()
        .filter(|(o, _)| !crate::zones::changing_zones_with_entering(g, *o))
        .collect();
    record(
        g,
        ok.iter()
            .map(|(obj, by)| EntryAct::Sacrifice { obj: *obj, by: *by }),
    );
    Some(ok.into_iter().map(|(o, _)| (o, o)).collect())
}

/// Cards discarded while an effect is applied to how an object enters (the moves of
/// [`Game::discard_set_aside`], for `cause`): recorded, and answered as moving them would.
pub(crate) fn discarded(
    g: &mut Game,
    moves: &[MoveEv],
    cause: Option<PlayerId>,
    set_aside: bool,
) -> Option<Vec<Option<ObjectId>>> {
    if !recording(g) {
        return None;
    }
    let mut out = Vec::with_capacity(moves.len());
    for m in moves {
        let ok = !crate::zones::changing_zones_with_entering(g, m.obj);
        if ok {
            let m = Box::new(m.clone());
            let act = EntryAct::Discard {
                m,
                cause,
                set_aside,
            };
            record(g, [act]);
        }
        out.push(ok.then_some(m.obj));
    }
    Some(out)
}

/// Objects moved while an effect is applied to how an object enters: recorded (those that
/// can move), and answered as [`Game::move_objects`] does, each still the object it was.
/// (`None`, for moves to be made now: those of objects put onto the battlefield, but for
/// the entering one itself.)
pub(crate) fn moved(g: &mut Game, moves: &[MoveEv]) -> Option<Vec<Option<ObjectId>>> {
    let applying = g.zones.recording_entry.as_ref()?;
    let replaced = applying.instead.then_some(applying.entering);
    let others = |m: &MoveEv| Some(m.obj) != replaced;
    if moves.iter().any(|m| m.to == Zone::Battlefield && others(m)) {
        return None;
    }
    let mut out = Vec::with_capacity(moves.len());
    for m in moves {
        if Some(m.obj) == replaced {
            if let Some(r) = &mut g.zones.recording_entry {
                r.put = Some(Box::new(m.clone()));
            }
            out.push(Some(m.obj));
            continue;
        }
        let ok = g.can_move(m.obj)
            && !g.move_forbidden(m)
            && !crate::zones::changing_zones_with_entering(g, m.obj);
        if ok {
            let mut m = m.clone();
            // The abilities linked to the one exiling it find it (CR 607.2a).
            m.etb.link.get_or_insert(g.current_link);
            record(g, [EntryAct::Move(Box::new(m))]);
        }
        out.push(ok.then_some(m.obj));
    }
    Some(out)
}

/// Counters removed while an effect is applied to how an object enters: recorded; how many
/// are. `have`: how many of the kind there are.
pub(crate) fn counters_removed(
    g: &mut Game,
    target: Entity,
    kind: &str,
    have: u32,
    n: u32,
    by: Option<PlayerId>,
) -> Option<u32> {
    if !recording(g) {
        return None;
    }
    let n = have
        .saturating_sub(g.zones.claimed_counters(target, Some(kind)))
        .min(n);
    if n > 0 {
        record(
            g,
            [EntryAct::RemoveCounters {
                target,
                kind: kind.into(),
                n,
                by,
            }],
        );
    }
    Some(n)
}

/// Handles the instructions of an "as this enters" effect that no primitive above records.
/// Returns whether `e` was handled.
pub(crate) fn instruct(g: &mut Game, e: &Effect, ctx: &mut Ctx) -> bool {
    if !recording(g) || ctx.entering.is_none() {
        return false;
    }
    let later = |g: &mut Game, ctx: &Ctx, e: Effect| {
        let mut c = ctx.clone();
        c.entering = None;
        record(g, [EntryAct::Effect(Box::new(c), e)]);
    };
    match e {
        // "Turn all other nontoken creatures face down" (Ixidron).
        Effect::TurnFaceDown { what } => {
            let objs = g.resolve_objects(what, ctx);
            ctx.prev_happened = !objs.is_empty();
            ctx.set_var(
                vars::TURNED_FACE_DOWN,
                objs.iter().map(|o| Entity::Object(*o)).collect(),
            );
            record(g, objs.into_iter().map(EntryAct::TurnFaceDown));
            true
        }
        // "Put a phylactery counter on an artifact you control" (Phylactery Lich): which
        // one is chosen now (CR 614.12a). (Counters on the entering permanent itself
        // modify how it enters: `Game::effect_on_entering_object`.) What can have the
        // counters is settled now too, among the permanents there before the event: a "can't"
        // effect that exists as it's proposed applies (CR 614.17a), also Suncleanser's when
        // another of these entries sacrifices it (`counter-choice-excludes-what-cant-have-them`).
        Effect::AddCounters { what, kind, n } => {
            let n = g.eval_value(n, ctx);
            let chosen = crate::kw::counter_choice::chosen_for_counters(what, kind);
            let mut objs = g.resolve_objects(&chosen, ctx);
            objs.retain(|o| !crate::counter_rules::counters_prevented(g, *o, kind));
            ctx.prev_happened = !objs.is_empty();
            if !objs.is_empty() {
                let e = Effect::AddCounters {
                    what: Sel::All(Filter::Objects(objs)),
                    kind: kind.clone(),
                    n: Value::Const(n as i32),
                };
                later(g, ctx, e);
            }
            true
        }
        // The counters another of these entries removes are gone (Thief of Blood's
        // ruling): "for each counter removed this way" counts the others.
        Effect::StoreValue {
            var,
            value: value @ Value::CountersOn(sel, kind),
        } if !g.zones.entry_actions.is_empty() => {
            let claimed: u32 = g
                .eval_sel(sel, ctx)
                .into_iter()
                .map(|t| g.zones.claimed_counters(t, kind.as_deref()))
                .sum();
            let n = g.eval_value(value, ctx) - claimed as i64;
            ctx.nums.insert(*var, n.max(0));
            true
        }
        // Nothing else in the entries depends on these.
        Effect::Mill { .. }
        | Effect::LoseLife { .. }
        | Effect::AddPlayerCounters { .. }
        | Effect::CreateEmblem { .. }
        | Effect::SetDayNight { .. } => {
            later(g, ctx, e.clone());
            ctx.prev_happened = true;
            true
        }
        _ => false,
    }
}

/// Does what was recorded while the entries of `finals` were worked out.
pub(crate) fn perform(g: &mut Game, actions: Vec<EntryAction>, finals: &mut [(usize, ReplEvent)]) {
    if actions.is_empty() {
        return;
    }
    let entering: Vec<ObjectId> = finals
        .iter()
        .filter_map(|(_, e)| match e {
            ReplEvent::Move(m) if m.to == Zone::Battlefield => Some(m.obj),
            _ => None,
        })
        .collect();
    let actions: Vec<EntryAct> = actions.into_iter().map(|a| a.act).collect();
    let linked_before: Vec<_> = entering
        .iter()
        .map(|o| (*o, g.obj(*o).linked.clone()))
        .collect();
    // Everything that changes zones does so at the same time.
    let mut sacrifices = Vec::new();
    let mut discards = Vec::new();
    let mut moves = Vec::new();
    for a in &actions {
        match a {
            EntryAct::Sacrifice { obj, by } => sacrifices.push((*obj, *by)),
            EntryAct::Discard {
                m,
                cause,
                set_aside,
            } if g.can_move(m.obj) => {
                discards.push((moves.len(), *cause, *set_aside));
                moves.push((**m).clone());
            }
            EntryAct::Move(m) if g.can_move(m.obj) => moves.push((**m).clone()),
            _ => {}
        }
    }
    let (sacrificed, mut together) = g.sacrifice_moves(&sacrifices);
    let first = together.len();
    together.append(&mut moves);
    if !together.is_empty() {
        let was: Vec<(ObjectId, Option<PlayerId>, bool)> = together
            .iter()
            .map(|m| (m.obj, m.by, crate::reveal::is_revealed(g, m.obj)))
            .collect();
        let since = g.events.len();
        let news = g.move_objects(together);
        g.note_sacrificed(&sacrificed);
        for (i, cause, set_aside) in discards {
            if let (Some(card), (old, Some(player), shown)) = (news[first + i], was[first + i]) {
                let shown = shown || set_aside;
                let known = crate::discard_rules::known(g, old, card, shown, since);
                g.emit(Event::Discarded {
                    player,
                    card,
                    known,
                    by: cause,
                });
            }
        }
    }
    for a in actions {
        match a {
            EntryAct::RemoveCounters {
                target,
                kind,
                n,
                by,
            } if target.object().is_none_or(|o| g.is_live(o)) => {
                g.remove_counters_by(target, &kind, n, by);
            }
            EntryAct::TurnFaceDown(o) => {
                crate::facedown::turn_face_down(g, o);
            }
            EntryAct::Effect(mut c, e) => g.exec(&e, &mut c),
            _ => {}
        }
    }
    // The permanent's abilities refer to the cards exiled as it entered (CR 607.2a).
    for (o, before) in linked_before {
        let mut new = Vec::new();
        for (link, objs) in &g.obj(o).linked {
            let had = before.get(link).map_or(&[][..], |v| &v[..]);
            new.extend(
                objs.iter()
                    .filter(|x| !had.contains(x))
                    .map(|x| (*link, *x)),
            );
        }
        if new.is_empty() {
            continue;
        }
        for (_, e) in finals.iter_mut() {
            if let ReplEvent::Move(m) = e {
                if m.obj == o {
                    m.etb.exiled_as_it_entered.extend(new.iter().cloned());
                }
            }
        }
    }
}
