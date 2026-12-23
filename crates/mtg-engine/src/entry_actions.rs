//! What replacement effects that modify how permanents enter the battlefield have players do
//! besides modifying the entry: "As this creature enters, sacrifice any number of
//! creatures", "you may return a nonland permanent you control to its owner's hand", "exile
//! any number of creature cards from your graveyard", "remove all counters from all
//! permanents" (CR 614.1c, 614.12a, 702.82a).
//!
//! Applying a replacement effect isn't performing what it says: it modifies the
//! instructions about to be carried out. So how the permanents of one move enter is worked
//! out in full, every choice made, while every other object is still where it is; what
//! those effects say to do is recorded ([`ZoneState::entry_actions`]) and done, all of it
//! together, as the permanents enter (register `entries-worked-out-before-anything-moves`).
//! A Corpsejack Menace devoured by Thromok the Insatiable still doubles its counters, and a
//! Golgari Grave-Troll entering with a Sutured Ghoul counts the cards the Ghoul exiles.
//!
//! While an "as this enters" effect is being applied ([`ZoneState::recording_entry`]) the
//! primitives that move objects, turn them face down or remove their counters record what
//! they'd do and answer as though it were done ("each card exiled this way"). An object or
//! a counter used so is claimed: no other effect of these entries can use it (CR 614.13a;
//! Thief of Blood's ruling, 2015-11-04).
//!
//! What a permanent whose entry was replaced by something else would have had done isn't
//! done: the event it was part of never happens (CR 614.6).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::{MoveEv, ReplEvent, ReplKey};
use crate::types::*;
use crate::zones::ZoneState;

/// Something to be done as the objects of a move enter the battlefield.
#[derive(Clone, Debug)]
pub struct EntryAction {
    /// The entering object whose replacement effect said so.
    pub entering: ObjectId,
    pub act: EntryAct,
}

#[derive(Clone, Debug)]
pub enum EntryAct {
    /// `by` sacrifices a permanent.
    Sacrifice {
        obj: ObjectId,
        by: PlayerId,
    },
    /// A player discards a card. `cause`: the player whose spell or ability has them do it.
    Discard {
        m: Box<MoveEv>,
        cause: Option<PlayerId>,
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

/// What's done instead of an object's entering ("If this land would enter, sacrifice two
/// untapped lands instead. If you do, put this land onto the battlefield."), once how the
/// objects entering with it enter is worked out. `applied`: the replacement effects already
/// applied to the event (CR 614.5).
#[derive(Clone, Debug)]
pub struct InsteadOfEntering {
    pub ctx: Ctx,
    pub effect: Effect,
    pub applied: Vec<ReplKey>,
}

/// Records what an "as this enters" effect being applied has done; false if none is.
fn record(g: &mut Game, acts: impl IntoIterator<Item = EntryAct>) -> bool {
    let Some(entering) = g.zones.recording_entry else {
        return false;
    };
    g.zones
        .entry_actions
        .extend(acts.into_iter().map(|act| EntryAction { entering, act }));
    true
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

/// Permanents sacrificed while an "as this enters" effect is applied: recorded, and
/// answered as [`Game::sacrifice_simultaneously`] does (old object, new object: itself).
pub(crate) fn sacrificed(
    g: &mut Game,
    what: &[(ObjectId, PlayerId)],
) -> Option<Vec<(ObjectId, ObjectId)>> {
    g.zones.recording_entry?;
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

/// Cards discarded while an "as this enters" effect is applied (the moves of
/// [`Game::discard_together`], for `cause`): recorded, and answered as moving them would.
pub(crate) fn discarded(
    g: &mut Game,
    moves: &[MoveEv],
    cause: Option<PlayerId>,
) -> Option<Vec<Option<ObjectId>>> {
    g.zones.recording_entry?;
    let mut out = Vec::with_capacity(moves.len());
    for m in moves {
        let ok = !crate::zones::changing_zones_with_entering(g, m.obj);
        if ok {
            let m = Box::new(m.clone());
            record(g, [EntryAct::Discard { m, cause }]);
        }
        out.push(ok.then_some(m.obj));
    }
    Some(out)
}

/// Objects moved while an "as this enters" effect is applied: recorded (those that can
/// move), and answered as [`Game::move_objects`] does, each still the object it was.
pub(crate) fn moved(g: &mut Game, moves: &[MoveEv]) -> Option<Vec<Option<ObjectId>>> {
    g.zones.recording_entry?;
    if moves.iter().any(|m| m.to == Zone::Battlefield) {
        return None;
    }
    let mut out = Vec::with_capacity(moves.len());
    for m in moves {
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

/// Counters removed while an "as this enters" effect is applied: recorded; how many are.
/// `have`: how many of the kind there are.
pub(crate) fn counters_removed(
    g: &mut Game,
    target: Entity,
    kind: &str,
    have: u32,
    n: u32,
    by: Option<PlayerId>,
) -> Option<u32> {
    g.zones.recording_entry?;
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
    if g.zones.recording_entry.is_none() || ctx.entering.is_none() {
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
        // modify how it enters: `Game::effect_on_entering_object`.)
        Effect::AddCounters { what, kind, n } => {
            let n = g.eval_value(n, ctx);
            let objs = g.resolve_objects(what, ctx);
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

/// Does what was recorded while the entries of `finals` were worked out, for the objects
/// that do enter.
pub(crate) fn perform(g: &mut Game, actions: Vec<EntryAction>, finals: &mut [(usize, ReplEvent)]) {
    let entering: Vec<ObjectId> = finals
        .iter()
        .filter_map(|(_, e)| match e {
            ReplEvent::Move(m) if m.to == Zone::Battlefield => Some(m.obj),
            _ => None,
        })
        .collect();
    let actions: Vec<EntryAct> = actions
        .into_iter()
        .filter(|a| entering.contains(&a.entering))
        .map(|a| a.act)
        .collect();
    if actions.is_empty() {
        return;
    }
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
            EntryAct::Discard { m, cause } if g.can_move(m.obj) => {
                discards.push((moves.len(), *cause));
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
        let by: Vec<Option<PlayerId>> = together.iter().map(|m| m.by).collect();
        let news = g.move_objects(together);
        g.note_sacrificed(&sacrificed);
        for (i, cause) in discards {
            if let (Some(card), Some(player)) = (news[first + i], by[first + i]) {
                g.emit(Event::Discarded {
                    player,
                    card,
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
