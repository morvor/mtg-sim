//! Triggered abilities (CR 603): detecting triggers from events, putting them on the
//! stack, state triggers, and delayed triggers.

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::Event;
use crate::events::LookbackSnapshot;
use crate::game::*;
use crate::object::*;
use crate::once_each_turn::{self, OnceAction};
use crate::turn::Step;
use crate::types::*;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// `Event::Custom` name: a triggered ability was removed as it was put on the stack, for
/// want of a legal mode or target (CR 603.3c–d); `obj` is the removed ability, `player` its
/// controller. It had triggered all the same, so an ability that triggers on it triggering
/// (Historian's Boon, Strict Proctor, Aboleth Spawn, Firebender Ascension) does (CR 603.2,
/// 603.3b).
pub const TRIGGERED_ABILITY_REMOVED: &str = "triggered ability removed (603.3c-d)";

/// `Event::Custom` name: a triggered ability that triggered is never put on the stack,
/// because the player who would control it has left the game (CR 800.4d); `obj` is its last
/// known information (an ability object out of every zone, as it would have been put on the
/// stack, without modes or targets), `player` that player. It had triggered all the same
/// (CR 603.2), so an ability that triggers on it triggering does: an opponent's Aboleth
/// Spawn copies it (from that information, CR 707.10).
pub const TRIGGERED_ABILITY_NOT_PUT_ON_STACK: &str =
    "triggered ability not put on the stack (800.4d)";

/// The triggered ability (and its source) an event says triggered, for abilities that
/// trigger on another ability triggering: one put on the stack
/// (`Event::AbilityTriggeredOnStack`), one removed as it would have been put there
/// ([`TRIGGERED_ABILITY_REMOVED`]) or one never put there because its controller left the
/// game ([`TRIGGERED_ABILITY_NOT_PUT_ON_STACK`]).
pub fn ability_that_triggered(g: &Game, ev: &Event) -> Option<(ObjectId, ObjectId)> {
    match ev {
        Event::AbilityTriggeredOnStack { ability, source } => Some((*ability, *source)),
        Event::Custom {
            name, obj: Some(a), ..
        } if name == TRIGGERED_ABILITY_REMOVED || name == TRIGGERED_ABILITY_NOT_PUT_ON_STACK => {
            match g.try_obj(*a)?.stack.as_deref().map(|s| &s.kind) {
                Some(StackKind::Triggered { source, .. }) => Some((*a, *source)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether a triggered ability's trigger condition is another ability triggering (CR
/// 603.3b's second part): "Whenever [an event] causes a triggered ability to trigger",
/// "Whenever the final chapter ability of a Saga you control triggers".
pub fn triggers_on_an_ability_triggering(a: &AbilityDef) -> bool {
    fn cond(t: &TriggerCond) -> bool {
        match t {
            TriggerCond::AbilityTriggered { .. } => true,
            TriggerCond::Where { trigger, .. } => cond(trigger),
            TriggerCond::AnyOf(v) => !v.is_empty() && v.iter().all(cond),
            TriggerCond::Custom(n) => n == crate::kw::trigger_events::FINAL_CHAPTER_TRIGGERS,
            _ => false,
        }
    }
    matches!(&a.kind, AbilityKind::Triggered(t) if cond(&t.trigger))
}

/// Those of `sources` that trigger on another ability triggering (`EventInfo::seen_by`).
fn watching_abilities_trigger(
    sources: &[(ObjectId, PlayerId, Ability)],
) -> Arc<Vec<(ObjectId, PlayerId, Ability)>> {
    Arc::new(
        sources
            .iter()
            .filter(|(_, _, a)| triggers_on_an_ability_triggering(a))
            .cloned()
            .collect(),
    )
}

/// Extra keys used in [`GameObject::triggers_this_turn`] besides plain ability uids
/// (ability uids are small counters, so the high bits are free).
pub mod turn_keys {
    /// Times an activated or triggered ability has resolved this turn (CR 603.7h).
    pub const RESOLVED: u64 = 1 << 63;
    /// The players who took a "Do this only once each turn" action this turn (CR 603.2h),
    /// one bit each (`once_each_turn`).
    pub const DONE_ONCE: u64 = 1 << 62;
}

/// The declared attackers grouped by the player who controlled each as it was declared
/// (`as_declared`; the declaring player when that isn't recorded), in player order: the
/// attacking players of the declaration (CR 508.3d, 805.10a).
fn attackers_by_player(
    attackers: &[(ObjectId, Entity)],
    declared_by: PlayerId,
    as_declared: &[(std::sync::Arc<crate::object::Characteristics>, PlayerId)],
) -> Vec<(PlayerId, Vec<ObjectId>)> {
    let mut by: BTreeMap<PlayerId, Vec<ObjectId>> = BTreeMap::new();
    for (i, (a, _)) in attackers.iter().enumerate() {
        let ctl = as_declared.get(i).map(|x| x.1).unwrap_or(declared_by);
        by.entry(ctl).or_default().push(*a);
    }
    by.into_iter().collect()
}

/// Whether a triggered ability with this trigger condition "looks back in time" for the
/// event: whether it triggers, and what the objects involved look like, is determined
/// from the game immediately before the event (CR 603.10). (A condition this accepts for
/// some event is one [`may_look_back`] accepts.)
pub fn looks_back(cond: &TriggerCond, ev: &Event) -> bool {
    match (cond, ev) {
        (TriggerCond::AnyOf(v), ev) => v.iter().any(|c| looks_back(c, ev)),
        (
            TriggerCond::Where { trigger: c, .. }
            | TriggerCond::Batched { trigger: c, .. }
            | TriggerCond::FirstTimeEachTurn(c)
            | TriggerCond::ThisTurn(c)
            | TriggerCond::UntilYourNextTurn(c)
            | TriggerCond::ThisCombat(c)
            | TriggerCond::ForAsLongAs(c, _)
            | TriggerCond::Noncombat(c),
            ev,
        ) => looks_back(c, ev),
        // CR 603.10a: leaves-the-battlefield abilities (also losing control of a
        // permanent by its leaving the battlefield).
        (
            TriggerCond::LeavesBattlefield(_) | TriggerCond::Dies(_) | TriggerCond::LoseControl(_),
            Event::ZoneChange {
                from: Zone::Battlefield,
                ..
            },
        ) => true,
        // CR 603.10a: leaving the battlefield or a graveyard, or an object all players
        // can see being put into a hand or library. "From anywhere" triggers are never
        // leaves-the-battlefield abilities (CR 603.6c).
        // Abilities that trigger on entering the battlefield are enters-the-battlefield
        // abilities (CR 603.6a) even when they say where the permanent came from ("enters
        // from a graveyard"): they don't look back.
        (
            TriggerCond::ZoneChange {
                to: Some(ZoneKind::Battlefield),
                ..
            },
            _,
        ) => false,
        (TriggerCond::ZoneChange { from, to, .. }, Event::ZoneChange { from: zf, .. }) => {
            match from {
                Some(ZoneKind::Battlefield) | Some(ZoneKind::Graveyard) => true,
                _ => {
                    matches!(to, Some(ZoneKind::Hand) | Some(ZoneKind::Library))
                        && zf.is_public()
                        && *zf != Zone::Nowhere
                }
            }
        }
        // CR 603.10a: sacrificing a permanent.
        // They're matched against the zone change itself (see `trigger_matches`), so the
        // sacrificed permanent's own "when you sacrifice ~" ability triggers.
        (
            TriggerCond::Sacrificed(_) | TriggerCond::YouSacrifice(_),
            Event::ZoneChange {
                from: Zone::Battlefield,
                cause: crate::events::MoveCause::Sacrifice,
                ..
            },
        ) => true,
        // CR 603.10c: becoming unattached.
        (
            TriggerCond::BecomesUnattached(_)
            | TriggerCond::AttachChanged {
                attached: false, ..
            },
            Event::Unattached { .. },
        ) => true,
        // CR 603.10e: a spell being countered.
        (TriggerCond::SpellCountered(_), Event::Countered { .. }) => true,
        // Airbending permanents: the action is done by exiling them (CR 701.65b), so a
        // permanent exiled this way sees it, as it sees another one leave the battlefield
        // (interpretation `airbent-permanent-sees-itself-airbent`).
        (TriggerCond::PlayerAction { name, .. }, ev) => crate::kwa::bending::airbent(ev)
            .is_some_and(|_| name.as_str() == crate::kwa::bending::AIRBENT_EVENT),
        // CR 603.10f: a player losing the game. The event is checked before the player's
        // objects leave the game (CR 800.4a, `Game::player_loses`), so the losing player's
        // objects still see it; the one exception is the ability of an object that leaves
        // with the loser (`crate::leaves_with_loser`).
        (TriggerCond::PlayerLoses, Event::PlayerLost { .. }) => true,
        // Keyword-defined triggers, e.g. exploiting (sacrificing) a creature.
        (TriggerCond::Custom(name), ev) => crate::kw::custom_trigger_looks_back(name, ev),
        // A spell or ability destroying a permanent or countering a spell (CR 603.10a,
        // 603.10e).
        (c, ev) if crate::event_causes::looks_back(c, ev) => true,
        _ => false,
    }
}

/// What `source` says of `s`, which deals or dealt damage: "an Archer you control" is a
/// permanent (or was one as it last existed), not a kindred spell (Greatbow Doyen's ruling) or a
/// creature card that was cycled (CR 109.2).
pub fn said_of_source<'f>(g: &Game, s: ObjectId, source: &'f Filter) -> Cow<'f, Filter> {
    if g.obj(s).zone == Zone::Battlefield {
        Cow::Borrowed(source)
    } else {
        Cow::Owned(source.said_of_permanents())
    }
}

/// Whether an ability with this trigger condition can look back in time for some event
/// (the conditions [`looks_back`] and `phase_out_trigger` accept, CR 603.10; keep them in
/// step): only such an ability's intervening "if" is checked, as it triggers, against how
/// the permanents looked immediately before its event (`Game::eval_intervening`), so the
/// look-back snapshot keeps their appearance only while one functions
/// (`Game::lookback_snapshot`). Keyword-defined conditions and an ability triggering
/// count as able to.
pub(crate) fn may_look_back(cond: &TriggerCond) -> bool {
    match cond {
        TriggerCond::AnyOf(v) => v.iter().any(may_look_back),
        TriggerCond::Where { trigger: c, .. }
        | TriggerCond::Batched { trigger: c, .. }
        | TriggerCond::FirstTimeEachTurn(c)
        | TriggerCond::ThisTurn(c)
        | TriggerCond::UntilYourNextTurn(c)
        | TriggerCond::ThisCombat(c)
        | TriggerCond::ForRestOfGame(c)
        | TriggerCond::ForAsLongAs(c, _)
        | TriggerCond::Noncombat(c) => may_look_back(c),
        TriggerCond::ZoneChange { from, to, .. } => {
            *to != Some(ZoneKind::Battlefield)
                && (matches!(from, Some(ZoneKind::Battlefield | ZoneKind::Graveyard))
                    || matches!(to, Some(ZoneKind::Hand | ZoneKind::Library)))
        }
        TriggerCond::LeavesBattlefield(_)
        | TriggerCond::Dies(_)
        | TriggerCond::LoseControl(_)
        | TriggerCond::Sacrificed(_)
        | TriggerCond::YouSacrifice(_)
        | TriggerCond::BecomesUnattached(_)
        | TriggerCond::AttachChanged {
            attached: false, ..
        }
        | TriggerCond::SpellCountered(_)
        | TriggerCond::PlayerLoses
        | TriggerCond::DestroyedBy { .. }
        | TriggerCond::CounteredBy { .. }
        | TriggerCond::PhasesOut(_)
        | TriggerCond::Phases {
            phased_in: false, ..
        }
        | TriggerCond::AbilityTriggered { .. }
        | TriggerCond::Custom(_) => true,
        TriggerCond::PlayerAction { name, .. } => {
            name.as_str() == crate::kwa::bending::AIRBENT_EVENT
        }
        _ => false,
    }
}

/// Whether a trigger condition is a "phases out" trigger, which looks back in time
/// (CR 603.10b).
fn phase_out_trigger(cond: &TriggerCond) -> bool {
    match cond {
        TriggerCond::PhasesOut(_)
        | TriggerCond::Phases {
            phased_in: false, ..
        } => true,
        TriggerCond::AnyOf(v) => v.iter().any(phase_out_trigger),
        TriggerCond::Where { trigger: c, .. }
        | TriggerCond::FirstTimeEachTurn(c)
        | TriggerCond::ThisTurn(c)
        | TriggerCond::UntilYourNextTurn(c)
        | TriggerCond::ThisCombat(c)
        | TriggerCond::ForAsLongAs(c, _) => phase_out_trigger(c),
        _ => false,
    }
}

/// Whether the condition `f` of an ability that triggers on a spell speaks of its target `e` ("a
/// spell that targets one or more creatures": of the creatures). One that doesn't say what the
/// spell targets ("with a single target") speaks of all.
fn speaks_of_target(g: &Game, f: &Filter, e: Entity, ctx: &Ctx) -> bool {
    use crate::target_rules::{described_object, target_matches};
    match f {
        Filter::And(v) => v.iter().all(|x| speaks_of_target(g, x, e, ctx)),
        Filter::Targets(t) => e.object().is_some_and(|o| described_object(g, o, t, ctx)),
        Filter::StackTargets(t) => match &**t {
            TargetsFilter::Targets { objects, players }
            | TargetsFilter::Only { objects, players } => {
                target_matches(g, e, objects, players, ctx)
            }
            TargetsFilter::Count(_) => true,
        },
        _ => true,
    }
}

impl Game {
    /// Those of a spell's targets that the condition `filter` of an ability triggering on it
    /// speaks of, each once (`EventInfo::spell_targets`).
    fn spell_targets(&self, spell: ObjectId, filter: &Filter, ctx: &Ctx) -> Vec<Entity> {
        let mut out = Vec::new();
        for e in crate::copy_rules::targets_of(self, spell) {
            if !out.contains(&e) && speaks_of_target(self, filter, e, ctx) {
                out.push(e);
            }
        }
        out
    }

    /// Processes pending events: records turn history and detects triggered abilities.
    /// Events emitted while this runs (by a triggered mana ability resolving right away,
    /// CR 605.4a) aren't processed in the middle of it but right after it, before this
    /// returns — not left for a later check that might come only after a player has
    /// received priority.
    pub fn flush_events(&mut self) {
        if self.events.is_empty() || self.timing.flushing {
            return;
        }
        self.timing.flushing = true;
        for _ in 0..100 {
            self.flush_events_now();
            if self.events.is_empty() {
                break;
            }
        }
        self.timing.flushing = false;
    }

    fn flush_events_now(&mut self) {
        // CR 610.3, 610.4: "until" effects end immediately after their event.
        crate::until::check_untils(self);
        if self.dirty {
            self.recompute();
        }
        let events = std::mem::take(&mut self.events);
        let performers = self.take_performers(events.len());
        let performer = |i: usize| performers.get(i).copied().flatten();
        self.event_feed.record(&events);
        crate::settle_export::flushed(&events);
        // Snapshots taken just before zone changes, for events that follow them and look
        // back in time (sacrifices, countering, becoming unattached).
        let mut recent: Vec<(ObjectId, Arc<LookbackSnapshot>)> = Vec::new();
        let mut once_delayed: Vec<(u32, EventInfo)> = Vec::new();
        // CR 603.2: an ability triggers when its event occurs. Objects that came into
        // their zone in a later batch of these events (a card put into a graveyard after a
        // land entered) didn't exist then, so they can't trigger on earlier events.
        let mut born_later: BTreeSet<ObjectId> = BTreeSet::new();
        let mut batch_of_event = 0;
        for ev in &events {
            match ev {
                Event::BatchBoundary => batch_of_event += 1,
                Event::ZoneChange { new, .. } if batch_of_event > 0 => {
                    born_later.insert(*new);
                }
                _ => {}
            }
        }
        let mut batch_start = 0;
        // CR 603.10d: who controlled each permanent whose control changes in the current
        // batch immediately before those simultaneous changes.
        let mut control_before = control_before_fn(&events[batch_start..]);
        // The events of the current batch that haven't been processed yet: while triggers
        // are detected for one, those after it in the batch (`Game::batch_ahead`).
        self.batch_ahead = batch_of(&events[batch_start..]);
        self.lookback_battlefield = battlefield_before(self, &events[batch_start..]);
        self.lookback_appearance = appearance_before(&events[batch_start..]);
        // The abilities that may trigger, and how often characteristics had been computed when
        // they were listed: listed again only once something has happened.
        let mut listed: Option<(u64, Vec<(ObjectId, PlayerId, Ability)>)> = None;
        for (i, ev) in events.iter().enumerate() {
            if matches!(ev, Event::BatchBoundary) {
                let by = performers.get(batch_start..i).unwrap_or_default();
                self.check_batch_triggers(&events[batch_start..i], by, &born_later);
                batch_start = i + 1;
                control_before = control_before_fn(&events[batch_start..]);
                self.batch_ahead = batch_of(&events[batch_start..]);
                self.lookback_battlefield = battlefield_before(self, &events[batch_start..]);
                self.lookback_appearance = appearance_before(&events[batch_start..]);
                // The next batch's objects exist from now on.
                for e in events[batch_start..]
                    .iter()
                    .take_while(|e| !matches!(e, Event::BatchBoundary))
                {
                    if let Event::ZoneChange { new, .. } = e {
                        born_later.remove(new);
                    }
                }
                continue;
            }
            self.record_history(ev);
            if let Event::ZoneChange {
                old,
                lookback: Some(lb),
                ..
            } = ev
            {
                recent.push((*old, lb.clone()));
            }
            // Recorded before detection so "for the first time each turn" can see which
            // events of this turn precede this one.
            self.turn_events.push(ev.clone());
            self.batch_ahead.pop_front();
            if let Some(f) = self.observer.as_ref().map(|o| o.on_event.clone()) {
                f(self, ev);
            }
            // CR 603.10: what triggers on a spell being cast is checked immediately after it's
            // cast, when an effect lasting until then has ended.
            crate::until::end_until_spell_cast(self, ev);
            let computed = crate::layers::computations();
            self.timing.same_board = !self.dirty
                && self.events.is_empty()
                && listed.as_ref().is_some_and(|(then, _)| *then == computed);
            let functioning = match listed.take() {
                Some((_, sources)) if self.timing.same_board => sources,
                _ => self.current_trigger_sources(),
            };
            let found = self.as_performed_by(performer(i), |g| {
                g.detect_triggers(ev, &functioning, &recent, &born_later, &control_before)
            });
            listed = Some((computed, functioning));
            once_delayed.extend(found);
        }
        self.timing.same_board = false;
        self.batch_ahead.clear();
        let by = performers.get(batch_start..).unwrap_or_default();
        self.check_batch_triggers(&events[batch_start..], by, &born_later);
        self.lookback_battlefield = None;
        self.lookback_appearance = None;
        self.fire_once_delayed(once_delayed);
        // Static abilities' conditions can depend on what happened this turn ("as long as
        // you've cast two or more spells this turn"): characteristics must be computed
        // again (CR 611.3a, 613.1).
        self.dirty = true;
        // Events emitted while detecting triggers (rare) are handled by the next pass of
        // `flush_events`.
    }

    /// The trigger event's information as the ability triggers on it, with how many of
    /// this turn's events have happened by then: the recorded ones, the trigger event
    /// among them, and the rest of its batch of simultaneous events (`batch_ahead`, which
    /// counts as having happened, interpretation
    /// `simultaneous-events-count-as-an-ability-triggers`). "If it's the first time ...
    /// this turn" is about the trigger event, and it's checked again as the ability
    /// resolves against these events only (CR 603.4; interpretation
    /// `first-time-is-about-the-trigger-event`).
    fn seen_as_triggered(&self, mut info: EventInfo) -> EventInfo {
        info.turn_events_seen = Some(self.turn_events.len() + self.batch_ahead.len());
        info
    }

    /// The controller of a trigger event's object as the trigger condition saw it: for an
    /// ability that looked back at a permanent leaving the battlefield (CR 603.10a), the
    /// player who controlled it there; otherwise its controller now (a card in a zone where
    /// it has no controller counts as its owner's, CR 108.4a). A "one or more" batch grouped
    /// by its objects' controllers (`BatchPer::ObjectController`) groups creatures that died
    /// by the players who controlled them, not by their owners.
    pub(crate) fn event_object_controller(&self, i: &EventInfo) -> Option<PlayerId> {
        let o = i.object?;
        let last = i
            .lki
            .filter(|_| !i.seen_in_new_zone.contains(&o))
            .and_then(|l| self.try_obj(l))
            .filter(|l| l.id != o && l.zone == Zone::Battlefield);
        Some(last.map_or(self.obj(o).controller, |l| l.controller))
    }

    /// The information of an ability that triggers now, outside the detection of an event
    /// (a state trigger, CR 603.8; a reflexive trigger, CR 603.12), stamped with this
    /// moment: every event of this turn so far, those not yet checked for triggers
    /// included. Its "for as long as" period starts then (CR 611.2b; GI22).
    pub(crate) fn stamped_now(&self, mut info: EventInfo) -> EventInfo {
        info.turn_events_seen = Some(crate::duration_windows::now(self).pos as usize);
        info
    }

    /// Checks the intervening "if" of an ability as it triggers (CR 603.4). For an ability
    /// that looks back in time (CR 603.10), the game looks at the permanents as they were
    /// immediately before the event (`Game::looking_back_at`): which permanents there were
    /// (those that left in it included), how those that stayed looked then (Drizzt
    /// Do'Urden's power with a dying Elesh Norn, Grand Cenobite still pumping him), and the
    /// event's object as it was then. Lifeline's "if another creature is on the
    /// battlefield", with every creature dying at once, is true as it triggers (its ruling
    /// has it check again, and do nothing, as it resolves); interpretation
    /// `lookback-intervening-if-sees-the-board-before`.
    pub(crate) fn eval_intervening(
        &mut self,
        cond: &Condition,
        ctx: &Ctx,
        looking_back: bool,
    ) -> bool {
        if !looking_back || self.lookback_battlefield.is_none() {
            return self.eval_cond(cond, ctx);
        }
        let mut c = ctx.clone();
        if let Some(e) = c.event.as_mut() {
            if let Some(old) = e.lki {
                e.object = Some(old);
            }
        }
        self.looking_back_at(&c, |g, c| g.eval_cond(cond, c))
    }

    /// Runs `f`, a check of whether an ability that looks back in time triggers, against
    /// the game immediately before the current batch of events (CR 603.10: the game "looks
    /// back in time" to determine if those abilities trigger, "using the existence of those
    /// abilities and the appearance of objects immediately prior to the event"), when the
    /// batch changed the battlefield: the context sees which permanents there were
    /// (`Ctx::battlefield_before`: those that left under their old ids, as they last
    /// existed, and not those that entered), and the permanents that stayed are seen as
    /// they looked then (`Game::lookback_appearance`, kept only while a triggered or
    /// delayed ability that can look back has an intervening "if" or a trigger condition
    /// reading other permanents, `Game::lookback_snapshot`): their objects are put back for
    /// `f` and restored after it (`f` only reads the game). (Those that left in the batch
    /// keep their last known information, with how they left the battlefield: not replaced;
    /// those that left in a later batch of the same events are seen as they were before
    /// this one, still as the objects that left, with their last known status.)
    pub(crate) fn looking_back_at<R>(&mut self, ctx: &Ctx, f: impl FnOnce(&Game, &Ctx) -> R) -> R {
        let Some(before) = self.lookback_battlefield.clone() else {
            return f(self, ctx);
        };
        let mut c = ctx.clone();
        c.battlefield_before = Some(before.clone());
        let mut swapped: Vec<crate::object::GameObject> = Vec::new();
        if let Some(app) = self.lookback_appearance.clone() {
            // The permanents still on the battlefield, and those that left in a later batch
            // of the same events (the instructions of one atomic action are a batch each,
            // `Game::end_event_batch`): seen as they were immediately before this batch, not
            // as they last existed when they left. (Those that left in this batch keep their
            // last known information: `appearance_before` leaves them out.)
            for o in app.iter() {
                let i = o.id.0 as usize;
                if self.battlefield.contains(&o.id) {
                    swapped.push(std::mem::replace(&mut self.objects[i], o.clone()));
                } else if before.contains(&o.id) {
                    // One that left in a later batch is still the object that left (not
                    // live), with its last known status: whether it was attacking, blocking,
                    // enchanted or equipped, what was attached to it (CR 608.2h), which its
                    // appearance doesn't hold (its combat is the game's, and it was removed
                    // from combat as it left, CR 506.4).
                    let mut x = o.clone();
                    x.next = self.objects[i].next;
                    x.left_battlefield = self.objects[i].left_battlefield.clone();
                    swapped.push(std::mem::replace(&mut self.objects[i], x));
                }
            }
        }
        let r = f(self, &c);
        for o in swapped {
            let i = o.id.0 as usize;
            self.objects[i] = o;
        }
        r
    }

    /// Marks the end of a group of simultaneous events (see [`Event::BatchBoundary`]).
    pub fn end_event_batch(&mut self) {
        if self.batch_hold == 0
            && self
                .events
                .last()
                .is_some_and(|e| !matches!(e, Event::BatchBoundary))
        {
            self.events.push(Event::BatchBoundary);
        }
    }

    /// Detects "whenever one or more …" triggers for a batch of simultaneous events
    /// (CR 603.2c): each such ability triggers once per batch (or once per player involved).
    /// `performers`: what performed each event (`Game::take_performers`).
    fn check_batch_triggers(
        &mut self,
        batch: &[Event],
        performers: &[Option<crate::event_causes::Performing>],
        born_later: &BTreeSet<ObjectId>,
    ) {
        let performer = |i: usize| performers.get(i).copied().flatten();
        // This turn's events before the batch (its own events are the last ones recorded).
        let before_batch = self.turn_events.len().saturating_sub(batch.len());
        // Permanents whose entering triggers nothing (Torpor Orb): their events trigger
        // only the abilities that matched the card leaving the zone it came from
        // (`ability-triggered-cause-is-the-event`).
        let entering_off: Vec<bool> = batch
            .iter()
            .map(|e| crate::kw::torpor::entering_triggers_nothing(self, e))
            .collect();
        if batch.is_empty() {
            return;
        }
        // The initiative's "whenever one or more creatures a player controls deal combat
        // damage to the player who has the initiative" (CR 727.2). (It reads only combat
        // damage, which a permanent's entering triggering nothing doesn't affect.)
        crate::monarch_initiative::detect_batch(self, batch);
        let mut sources = self.current_trigger_sources();
        sources.retain(|(id, _, _)| !born_later.contains(id));
        // An ability that triggers on an ability triggering doesn't look back in time (CR
        // 603.10): one whose permanent left in this batch (Strict Proctor devoured by the
        // creature entering) doesn't see what the batch triggers.
        let seen_by = watching_abilities_trigger(&sources);
        // Leaves-the-battlefield look back in time (CR 603.10a): the abilities that existed
        // immediately before the batch's events still see those that look back, whether
        // their permanent left in this batch (it keeps its last known information, zone
        // included, under its old id; it's no longer live) or stayed but no longer has the
        // ability because of the event (one it had only while a Cleric that died was
        // around).
        let mut seen: BTreeSet<(ObjectId, u64)> =
            sources.iter().map(|(id, _, a)| (*id, a.uid)).collect();
        let mut looking_back: BTreeSet<(ObjectId, u64)> = BTreeSet::new();
        for ev in batch {
            if let Event::ZoneChange {
                from: Zone::Battlefield,
                lookback: Some(lb),
                ..
            } = ev
            {
                for (id, ctl, a) in &lb.sources {
                    if seen.insert((*id, a.uid)) {
                        looking_back.insert((*id, a.uid));
                        sources.push((*id, *ctl, a.clone()));
                    }
                }
            }
        }
        let mut found: Vec<PendingTrigger> = Vec::new();
        for (src, ctl, a) in sources {
            let AbilityKind::Triggered(t) = &a.kind else {
                continue;
            };
            // A condition on a whole batch ("whenever ~ is dealt 3 or more damage": the
            // damage dealt to it at once, in total) is checked with the batch's totals. (So
            // is the qualifier of "the first time [A] or [one or more B] each turn during
            // your turn", whose events are detected only here, as the batch's.)
            let (batched, batch_cond) = match &t.trigger {
                TriggerCond::Where { trigger, cond }
                    if matches!(**trigger, TriggerCond::Batched { .. })
                        || first_time_over_batched(trigger).is_some() =>
                {
                    (&**trigger, Some(cond))
                }
                other => (other, None),
            };
            // A batched alternative: its events and its condition on the whole batch.
            // (With its position among the trigger's alternatives, recorded in the event
            // information, `EventInfo::alternative`.)
            type Alternative<'a> = (
                &'a Box<TriggerCond>,
                &'a BatchPer,
                Option<&'a Condition>,
                Option<u8>,
            );
            let first_time_any = first_time_over_batched(batched);
            let alternatives: Vec<Alternative<'_>> = match batched {
                TriggerCond::Batched { trigger, per } => vec![(trigger, per, batch_cond, None)],
                // "The first time [A] or [one or more B] ... each turn" (GI13): one trigger
                // event with alternatives, the first batch this turn with an event matching
                // any of them (see `first_time_over_batched`).
                TriggerCond::FirstTimeEachTurn(_) => match &first_time_any {
                    Some((trigger, per)) => vec![(trigger, per, batch_cond, None)],
                    None => continue,
                },
                // Batched alternatives of a trigger with several conditions: "when enchanted
                // creature becomes tapped or is dealt damage" (the other alternatives
                // trigger per event), "whenever one or more other permanents phase out
                // and whenever one or more other cards are put into exile" (each condition
                // is its own trigger event, CR 603.2c: a batch matching both triggers it
                // once for each). (A single trigger event with alternatives, "one or more
                // creatures fight or become blocked", is one `Batched` of an `AnyOf`.)
                TriggerCond::AnyOf(v) => {
                    let mut probe = Ctx::new(Some(src), ctl);
                    probe.link = a.link;
                    probe.ability_uid = a.uid;
                    // (An alternative may have a condition on its whole batch: "attacks
                    // or is dealt 3 or more damage".)
                    v.iter()
                        .enumerate()
                        .filter_map(|(i, c)| {
                            let i = u8::try_from(i).ok();
                            match c {
                                TriggerCond::Batched { trigger, per } => {
                                    Some((trigger, per, None, i))
                                }
                                TriggerCond::Where { trigger, cond } => match &**trigger {
                                    TriggerCond::Batched { trigger, per } => {
                                        Some((trigger, per, Some(cond), i))
                                    }
                                    _ => None,
                                },
                                _ => None,
                            }
                        })
                        .filter(|(t, _, _, _)| {
                            batch.iter().enumerate().any(|(i, ev)| {
                                self.as_performed_by(performer(i), |g| {
                                    !g.trigger_matches_ctx(t, &probe, ev).is_empty()
                                })
                            })
                        })
                        .collect()
                }
                _ => continue,
            };
            for (trigger, per, batch_cond, alternative) in alternatives {
                // "… for the first time each turn": the first batch this turn with a matching
                // event (its events are matched without the qualifier, see below).
                let (trigger, first_time) = match &**trigger {
                    TriggerCond::FirstTimeEachTurn(inner) => (&**inner, true),
                    other => (other, false),
                };
                // Filters like "the chosen color" refer to the ability's linked choices.
                let mut base = Ctx::new(Some(src), ctl);
                base.link = a.link;
                base.ability_uid = a.uid;
                let mut infos: Vec<EventInfo> = Vec::new();
                // CR 603.2d: how many additional times each event makes it trigger.
                let mut extras: Vec<usize> = Vec::new();
                let gone = looking_back.contains(&(src, a.uid));
                for (i, (ev, off)) in batch.iter().zip(&entering_off).enumerate() {
                    if gone && !looks_back(trigger, ev) {
                        continue;
                    }
                    // Torpor Orb: only an ability that matched the card leaving the zone it
                    // came from.
                    if *off && !self.matched_leaving_as_it_entered(trigger, &base, ev) {
                        continue;
                    }
                    // CR 603.10a: an event that looks back is seen only by abilities that
                    // existed immediately before it (a card returning from its graveyard
                    // doesn't see itself leave the graveyard).
                    if !gone && looks_back(trigger, ev) {
                        if let Event::ZoneChange {
                            lookback: Some(lb), ..
                        } = ev
                        {
                            if !lb
                                .sources
                                .iter()
                                .any(|(id, _, x)| *id == src && x.uid == a.uid)
                            {
                                continue;
                            }
                        }
                    }
                    // "Creatures dying don't cause abilities to trigger" (Hushbringer).
                    if !on_sacrifice(trigger)
                        && crate::kw::torpor::suppressed_for(
                            self,
                            ev,
                            Some(src),
                            ctl,
                            looks_back(trigger, ev),
                            self.matched_leaving_as_it_entered(trigger, &base, ev),
                        )
                    {
                        continue;
                    }
                    // (Looking back in time at the permanents immediately before the
                    // batch, CR 603.10, as for a single event.)
                    let looked_back = matches!(
                        ev,
                        Event::ZoneChange {
                            lookback: Some(_),
                            ..
                        }
                    ) && looks_back(trigger, ev);
                    let found = self.as_performed_by(performer(i), |g| {
                        if looked_back {
                            g.looking_back_at(&base, |g, c| g.trigger_matches_ctx(trigger, c, ev))
                        } else {
                            g.trigger_matches_ctx(trigger, &base, ev)
                        }
                    });
                    let matched = self.tag_triggering_event(trigger, &base, found, ev);
                    if !matched.is_empty() {
                        // CR 603.2d, 603.10a: as for a single event, the "triggers an
                        // additional time" effects that applied immediately before a
                        // permanent left (Teysa Karlov dying with the creatures).
                        let lb = match ev {
                            Event::ZoneChange {
                                lookback: Some(lb), ..
                            } => Some(&**lb),
                            _ => None,
                        };
                        let extra = self.additional_triggers(src, trigger, &base, ev, lb);
                        extras.extend(std::iter::repeat_n(extra, matched.len()));
                    }
                    infos.extend(matched);
                }
                if infos.is_empty() {
                    continue;
                }
                let key = |i: &EventInfo| match per {
                    BatchPer::Batch => None,
                    BatchPer::Player | BatchPer::AnyPlayer => i.player.map(|p| Entity::Player(p)),
                    BatchPer::Recipient => crate::event_causes::recipient(i),
                    BatchPer::Object => i.object.map(Entity::Object),
                    BatchPer::Other => i.other.map(Entity::Object),
                    BatchPer::OtherController => {
                        i.other.map(|o| Entity::Player(self.obj(o).controller))
                    }
                    BatchPer::ObjectController => {
                        self.event_object_controller(i).map(Entity::Player)
                    }
                    BatchPer::AttackingPlayer => i.attacking_player.map(Entity::Player),
                };
                let mut groups: Vec<Vec<EventInfo>> = Vec::new();
                let mut group_extra: Vec<usize> = Vec::new();
                for (info, extra) in infos.into_iter().zip(extras) {
                    match groups.iter().position(|g| key(&g[0]) == key(&info)) {
                        Some(i) => {
                            groups[i].push(info);
                            group_extra[i] = group_extra[i].max(extra);
                        }
                        None => {
                            groups.push(vec![info]);
                            group_extra.push(extra);
                        }
                    }
                }
                if first_time {
                    // Not if an earlier event this turn matched (for the same player, when
                    // grouped by player).
                    let earlier: Vec<Option<Entity>> = self.turn_events[..before_batch]
                        .iter()
                        .flat_map(|e| self.trigger_matches_ctx(trigger, &base, e))
                        .map(|i| key(&i))
                        .collect();
                    let keep: Vec<bool> = groups
                        .iter()
                        .map(|g| !earlier.iter().any(|k| k.is_none() || *k == key(&g[0])))
                        .collect();
                    let mut k = keep.iter();
                    groups.retain(|_| *k.next().unwrap_or(&true));
                    let mut k = keep.iter();
                    group_extra.retain(|_| *k.next().unwrap_or(&true));
                }
                // "one or more opponents each ...": only the first player's group that meets
                // the condition triggers it.
                let mut once_done = false;
                for (g, extra) in groups.into_iter().zip(group_extra) {
                    if once_done {
                        break;
                    }
                    let mut info = g[0].clone();
                    // Which alternative matched: the batched alternative's position, or
                    // (one batched event with alternatives, "one or more creatures fight or
                    // become blocked") the one all of the group's events matched, if any.
                    if alternative.is_some() {
                        info.alternative = alternative;
                    } else if g.iter().any(|i| i.alternative != info.alternative) {
                        info.alternative = None;
                    }
                    // "One or more creatures an opponent controls ..., that opponent ...": the
                    // opponent the group is for, whose creatures they were as it triggered
                    // (`that-opponent-fixed-as-it-triggers`).
                    let grouped_by = match per {
                        BatchPer::OtherController => g[0].other.map(|o| self.obj(o).controller),
                        BatchPer::ObjectController => self.event_object_controller(&g[0]),
                        _ => None,
                    };
                    if let Some(p) = grouped_by {
                        info.player = Some(p);
                    }
                    // "That much"/"that many": the total amount (damage, life, ...), or the
                    // number of events for events without an amount (objects entering, ...).
                    info.amount = g.iter().map(|i| i.amount).sum();
                    info.amounts = g.iter().map(|i| i.amount).collect();
                    info.recipients = crate::event_causes::damaged(trigger, &g);
                    info.counters = crate::event_causes::counters_together(&g);
                    // Die rolls always have an amount: their result, which a planar die roll
                    // doesn't have (CR 706.7).
                    let die_roll = matches!(trigger, TriggerCond::RollDie(_));
                    if !die_roll && g.iter().all(|i| i.amount == 0) {
                        info.amount = g.len() as i32;
                    }
                    // Each attack event reports the size of the whole declaration; "whenever
                    // one or more creatures you control attack, add that much mana" counts the
                    // matching attackers (one event each). A coin flip's amount says who won it:
                    // "that many" of "whenever you flip one or more coins" are the coins.
                    if matches!(trigger, TriggerCond::Attacks(_) | TriggerCond::FlipCoin(_)) {
                        info.amount = g.len() as i32;
                    }
                    info.objects = Vec::new();
                    info.players = Vec::new();
                    for p in g.iter().filter_map(|i| i.player) {
                        if !info.players.contains(&p) {
                            info.players.push(p);
                        }
                    }
                    for i in &g {
                        // An event about several objects at once (the creatures attacking a
                        // player) contributes all of them.
                        let own = match if matches!(per, BatchPer::Recipient) {
                            i.other
                        } else {
                            i.object.or(i.other)
                        } {
                            Some(o) => vec![o],
                            None => i.objects.clone(),
                        };
                        for o in own {
                            if !info.objects.contains(&o) {
                                info.objects.push(o);
                            }
                        }
                    }
                    // Each object as its own event was matched: where it went, or as it last
                    // existed (CR 603.10, 801.7a).
                    info.seen_in_new_zone = seen_in_new_zones(&g);
                    let mut ctx = base.clone();
                    ctx.event = Some(info.clone());
                    if batch_cond.is_some_and(|c| !self.qualifier_holds(c, &ctx)) {
                        continue;
                    }
                    if let Some(c) = &t.intervening_if {
                        let looking_back = batch.iter().any(|ev| {
                            matches!(
                                ev,
                                Event::ZoneChange {
                                    lookback: Some(_),
                                    ..
                                }
                            ) && looks_back(trigger, ev)
                        });
                        if !self.eval_intervening(c, &ctx, looking_back) {
                            continue;
                        }
                    }
                    once_done = matches!(per, BatchPer::AnyPlayer);
                    // CR 603.2h: "Do this only once each turn".
                    if t.do_once_per_turn
                        && once_each_turn::taken(self, OnceAction::new(src, a.uid, ctl))
                    {
                        continue;
                    }
                    if t.once_per_turn {
                        let n = self.objects[src.0 as usize]
                            .triggers_this_turn
                            .entry(crate::ability_origin::counted_as(a.uid))
                            .or_insert(0);
                        if *n > 0 {
                            continue;
                        }
                        *n += 1;
                    }
                    // "This ability triggers only once." / "only twice each turn": each time it
                    // would trigger, additional times included (Acrobatic Cheerleader's
                    // rulings); "only once each turn" likewise allows no additional time
                    // (register `once-each-turn-caps-additional-triggers`).
                    let wanted = if t.once_per_turn { 1 } else { 1 + extra };
                    let times = crate::trigger_limits::allowed(self, src, a.uid, t.limit, wanted);
                    let mut info = self.seen_as_triggered(info);
                    info.seen_by = Some(seen_by.clone());
                    for _ in 0..times {
                        self.trigger_order += 1;
                        found.push(PendingTrigger {
                            source: src,
                            controller: ctl,
                            ability: a.clone(),
                            event: info.clone(),
                            source_lki: Some(Box::new(self.obj(src).chars.clone())),
                            saved: None,
                            body: None,
                            order: self.trigger_order,
                        });
                    }
                }
            }
        }
        // Delayed triggered abilities about the batch ("whenever either of those creatures
        // deals combat damage this turn").
        found.extend(crate::delayed_batches::triggered_by_batch(
            self,
            batch,
            &entering_off,
        ));
        // CR 801.7: only events entirely within the controller's range of influence.
        found.retain(|t| crate::multiplayer::range::trigger_in_range(self, t));
        for t in found {
            if t.ability.is_mana_ability() {
                self.resolve_trigger_immediately(t);
            } else {
                self.pending_triggers.push(t);
            }
        }
    }

    fn record_history(&mut self, ev: &Event) {
        // Crimes (CR 700.13), descending (CR 700.11).
        crate::game_terms::on_event(self, ev);
        match ev {
            Event::SpellCast { spell, player, .. } => {
                self.history.spells_cast.push((*player, *spell));
                // Its colors as it was put on the stack (CR 601.2a; Mana Maze's ruling).
                let o = self.obj(*spell);
                let colors = o.stack.as_deref().and_then(|si| si.cast.announced_colors);
                self.history.last_spell_colors = Some(colors.unwrap_or(o.chars.colors));
            }
            Event::AttackersDeclared {
                player,
                attackers,
                as_declared,
            } => {
                for (p, _) in attackers_by_player(attackers, *player, as_declared) {
                    self.history.attacking_players.insert(p);
                }
                for (a, t) in attackers {
                    self.history.attackers.push(*a);
                    if let Entity::Player(p) = t {
                        self.history.players_attacked.insert(*p);
                    }
                }
            }
            Event::LandPlayed { player, .. } => {
                *self.history.lands_played.entry(*player).or_insert(0) += 1
            }
            Event::CrimeCommitted { player } => {
                *self.history.crimes.entry(*player).or_insert(0) += 1
            }
            Event::Damage { source, .. } => crate::kw::value_results::record_damage(self, *source),
            Event::ExcessDamage { obj, .. } => {
                crate::kw::value_results::record_excess_damage(self, *obj)
            }
            // What a permanent was as it entered (its characteristics are computed by
            // now): conditions about permanents that entered this turn look at that, not
            // at what it is later ("a face-down creature entered ...").
            Event::ZoneChange {
                new,
                to: Zone::Battlefield,
                ..
            } => {
                let o = self.obj(*new);
                let seen = (Arc::new(o.chars.clone()), o.face_down);
                if let Some(e) = self
                    .history
                    .permanents_entered
                    .iter_mut()
                    .rev()
                    .find(|e| e.id == *new && e.as_entered.is_none())
                {
                    e.as_entered = Some(seen);
                }
            }
            _ => {}
        }
    }

    /// All (source, controller, ability) triples whose triggered abilities currently
    /// function, excluding look-back handling. Objects that are at no time visible to all
    /// players (cards in hands and libraries) don't trigger (CR 603.2f).
    pub(crate) fn current_trigger_sources(&self) -> Vec<(ObjectId, PlayerId, Ability)> {
        let mut out = Vec::new();
        // (In the order of `live_objects`; this is asked for each event.)
        let public = [
            &self.battlefield,
            &self.stack,
            &self.exile,
            &self.command,
            &self.ante,
        ];
        let graveyards = self.players.iter().map(|p| &p.graveyard);
        for id in public.into_iter().chain(graveyards).flatten().copied() {
            let o = self.obj(id);
            if matches!(o.zone, Zone::Hand(_) | Zone::Library(_)) {
                continue;
            }
            for a in &o.chars.abilities {
                let zone = match &a.kind {
                    AbilityKind::Triggered(t) => t.zone,
                    _ => continue,
                };
                if self.ability_functions(o, zone, false) {
                    out.push((id, o.controller, a.clone()));
                }
            }
        }
        out
    }

    /// Detects triggered abilities for one event among those `functioning`
    /// ([`Game::current_trigger_sources`]), putting them in the pending list.
    /// Returns the matches of delayed triggers that trigger only once, which are resolved
    /// for a whole batch of simultaneous events by [`Game::fire_once_delayed`].
    fn detect_triggers(
        &mut self,
        ev: &Event,
        functioning: &[(ObjectId, PlayerId, Ability)],
        recent: &[(ObjectId, Arc<LookbackSnapshot>)],
        born_later: &BTreeSet<ObjectId>,
        control_before: &BTreeMap<ObjectId, PlayerId>,
    ) -> Vec<(u32, EventInfo)> {
        // "Creatures entering don't cause abilities to trigger" (Torpor Orb): only an
        // ability whose trigger event is the card leaving the zone it came from can still
        // trigger (`ability-triggered-cause-is-the-event`).
        let entering_off = crate::kw::torpor::entering_triggers_nothing(self, ev);
        let as_left = |obj: ObjectId| {
            let found = recent.iter().rev().find(|(o, _)| *o == obj);
            found.map(|(_, lb)| lb.clone())
        };
        let lookback: Option<Arc<LookbackSnapshot>> = match ev {
            Event::ZoneChange {
                lookback: Some(lb), ..
            } => Some(lb.clone()),
            Event::Sacrificed { obj, .. }
            | Event::Exploited { obj, .. }
            | Event::Countered { what: obj, .. }
            | Event::Destroyed { obj, .. }
            | Event::Unattached { obj, .. } => as_left(*obj),
            ev => crate::kwa::bending::airbent(ev).and_then(as_left),
        };
        // CR 603.10: normally, abilities existing immediately after the event are
        // checked; abilities that look back use the existence and appearance of objects
        // immediately before it.
        let mut sources: Vec<(ObjectId, PlayerId, Ability)> = Vec::new();
        for (id, ctl, a) in functioning {
            let (id, ctl) = (*id, *ctl);
            let AbilityKind::Triggered(t) = &a.kind else {
                continue;
            };
            if born_later.contains(&id) {
                continue;
            }
            if lookback.is_some() && looks_back(&t.trigger, ev) {
                continue;
            }
            // A "loses the game" ability of an object that leaves the game with the losing
            // player doesn't trigger (CR 603.10f, 800.4a; Share the Spoils ruling).
            if crate::leaves_with_loser::suppressed(self, id, &t.trigger, ev) {
                continue;
            }
            // "Ward abilities of those creatures don't trigger." (Nowhere to Run)
            if a.text.as_str() == crate::keywords::KeywordKind::Ward.name()
                && crate::kw::hexproof::ward_suppressed(self, id)
            {
                continue;
            }
            sources.push((id, ctl, a.clone()));
        }
        if let Some(lb) = &lookback {
            for (id, ctl, a) in &lb.sources {
                if let AbilityKind::Triggered(t) = &a.kind {
                    if looks_back(&t.trigger, ev) {
                        sources.push((*id, *ctl, a.clone()));
                    }
                }
            }
        }
        // CR 603.10b: abilities that trigger when a permanent phases out look back in
        // time, so the permanents that just phased out still have them.
        if let Event::PhasedOut { obj } = ev {
            let mut objs = vec![*obj];
            objs.extend(
                self.battlefield
                    .iter()
                    .copied()
                    .filter(|a| self.obj(*a).attached_to == Some(Entity::Object(*obj))),
            );
            for o in objs {
                let ob = self.obj(o);
                for a in &ob.chars.abilities {
                    if let AbilityKind::Triggered(t) = &a.kind {
                        if phase_out_trigger(&t.trigger)
                            && matches!(
                                t.zone,
                                FunctionZone::Battlefield | FunctionZone::BattlefieldOrCommand
                            )
                            && !sources.iter().any(|(s, _, x)| *s == o && x.uid == a.uid)
                        {
                            sources.push((o, ob.controller, a.clone()));
                        }
                    }
                }
            }
        }
        // CR 603.10d: "when you lose control of" abilities look back: they're controlled by
        // the player who controlled their source immediately before the change — the
        // object whose control changed, or one whose control changed at the same time
        // (Zidane taken with other permanents).
        if let Event::ControlChanged { obj, from, .. } = ev {
            for s in sources.iter_mut() {
                let before = if s.0 == *obj {
                    Some(*from)
                } else {
                    control_before.get(&s.0).copied()
                };
                if let Some(from) = before {
                    if let AbilityKind::Triggered(t) = &s.2.kind {
                        // (Also qualified: "whenever an opponent gains control of a
                        // permanent from you".)
                        let lose_control = match &t.trigger {
                            TriggerCond::Where { trigger, .. } => &**trigger,
                            other => other,
                        };
                        if matches!(lose_control, TriggerCond::LoseControl(_)) {
                            s.1 = from;
                        }
                    }
                }
            }
        }
        // The monarch's and the initiative's inherent triggered abilities (CR 726.2,
        // 727.2).
        if !entering_off {
            crate::monarch_initiative::detect(self, ev);
            // Keywords' sourceless triggered abilities (e.g. speed's, CR 702.179d).
            crate::kw::on_event(self, ev);
        }
        // CR 603.2, 603.3a: an ability that triggers on another ability triggering does so
        // when that ability triggers, under the control of the player who controls its source
        // then: those recorded then (their source may have left since), not those that
        // function as the ability is put on the stack.
        let seen_by = ability_that_triggered(self, ev).and_then(|(a, _)| {
            self.obj(a)
                .stack
                .as_deref()?
                .event
                .as_ref()?
                .seen_by
                .clone()
        });
        if let Some(seen_by) = seen_by {
            sources.retain(|(_, _, a)| !triggers_on_an_ability_triggering(a));
            sources.extend(seen_by.iter().cloned());
        }
        let seen_by = watching_abilities_trigger(&sources);
        let mut found: Vec<PendingTrigger> = Vec::new();
        for (src, ctl, a) in sources {
            let AbilityKind::Triggered(t) = &a.kind else {
                continue;
            };
            // Filters like "the chosen color" refer to the ability's linked choices.
            let mut base = Ctx::new(Some(src), ctl);
            base.link = a.link;
            base.ability_uid = a.uid;
            let left_zone = self.matched_leaving_as_it_entered(&t.trigger, &base, ev);
            if entering_off && !left_zone {
                continue;
            }
            // "Creatures dying don't cause abilities to trigger" (Hushbringer), "...
            // abilities of permanents your opponents control" (Elesh Norn).
            // (Not an ability that triggers on sacrificing it.)
            if !on_sacrifice(&t.trigger)
                && crate::kw::torpor::suppressed_for(
                    self,
                    ev,
                    Some(src),
                    ctl,
                    looks_back(&t.trigger, ev),
                    left_zone,
                )
            {
                continue;
            }
            // An ability that looks back in time sees the permanents immediately before the
            // event (CR 603.10): Kraven the Hunter's "a creature an opponent controls with
            // the greatest power among creatures that player controls dies" compares it
            // with the creatures dying with it too.
            let looking_back = lookback.is_some() && looks_back(&t.trigger, ev);
            let mut infos = if looking_back {
                self.looking_back_at(&base, |g, c| g.trigger_matches_ctx(&t.trigger, c, ev))
            } else {
                self.trigger_matches_ctx(&t.trigger, &base, ev)
            };
            // CR 805.4d: "each player's" step abilities about "that player" trigger for
            // each player on the active team.
            infos.extend(crate::teams::more_step_trigger_infos(
                self, t, &base, ev, &infos,
            ));
            let infos = self.tag_triggering_event(&t.trigger, &base, infos, ev);
            for info in infos {
                let mut ctx = Ctx::new(Some(src), ctl);
                ctx.link = a.link;
                // Which ability this is (e.g. one of several instances of a keyword,
                // CR 702.56b), as when it resolves.
                ctx.ability_uid = a.uid;
                ctx.event = Some(info.clone());
                // CR 603.4: intervening "if" must be true when the event occurs.
                if let Some(c) = &t.intervening_if {
                    if !self.eval_intervening(c, &ctx, looking_back) {
                        continue;
                    }
                }
                let counted = |g: &Game, key: u64| {
                    g.obj(src)
                        .triggers_this_turn
                        .get(&key)
                        .copied()
                        .unwrap_or(0)
                        > 0
                };
                if t.once_per_turn && counted(self, crate::ability_origin::counted_as(a.uid)) {
                    continue;
                }
                // CR 603.2h: "Do this only once each turn" — triggers only if the action
                // hasn't been taken this turn.
                if t.do_once_per_turn
                    && once_each_turn::taken(self, OnceAction::new(src, a.uid, ctl))
                {
                    continue;
                }
                if t.once_per_turn {
                    *self.objects[src.0 as usize]
                        .triggers_this_turn
                        .entry(crate::ability_origin::counted_as(a.uid))
                        .or_insert(0) += 1;
                }
                // CR 603.2d: effects may make an ability trigger additional times — not one
                // that triggers "only once each turn", which has just triggered this turn
                // (register `once-each-turn-caps-additional-triggers`).
                let times = if t.once_per_turn {
                    1
                } else {
                    1 + self.additional_triggers(src, &t.trigger, &base, ev, lookback.as_deref())
                };
                // "This ability triggers only once." / "only twice each turn": each time it
                // would trigger, additional times included (Acrobatic Cheerleader's
                // rulings).
                let times = crate::trigger_limits::allowed(self, src, a.uid, t.limit, times);
                let mut info = self.seen_as_triggered(info);
                info.seen_by = Some(seen_by.clone());
                for _ in 0..times {
                    self.trigger_order += 1;
                    found.push(PendingTrigger {
                        source: src,
                        controller: ctl,
                        ability: a.clone(),
                        event: info.clone(),
                        source_lki: Some(Box::new(self.obj(src).chars.clone())),
                        saved: None,
                        body: None,
                        order: self.trigger_order,
                    });
                }
            }
        }
        // Delayed triggers (CR 603.7).
        self.end_delayed_triggers_of_past_turns();
        let mut once_matches: Vec<(u32, EventInfo)> = Vec::new();
        // One-shot delayed triggers whose event happened with their intervening "if"
        // false: "at the beginning of the next end step, if ~ is still on the battlefield,
        // ..." doesn't trigger then, and never will (CR 603.7b: only the next time its
        // event occurs; CR 603.4).
        let mut spent: Vec<u32> = Vec::new();
        for d in self.delayed_triggers.clone() {
            let begins = match &d.trigger {
                TriggerCond::BeginningOf { .. } => true,
                // "at the beginning of the next end step, if ..." (CR 603.4).
                TriggerCond::Where { trigger, .. } => {
                    matches!(trigger.as_ref(), TriggerCond::BeginningOf { .. })
                }
                _ => false,
            };
            if begins {
                // "at the beginning of the next end step" doesn't fire in the step it was
                // created in (CR 513.2).
                // A cleanup step can be followed by another cleanup step in the same turn,
                // which is "the next cleanup step" (CR 514.3a); likewise an additional end
                // step that begins later (CR 500.8).
                if let Event::StepBegan { step, .. } = ev {
                    if d.created_step == Some(*step)
                        && d.created_turn == self.turn.number
                        && d.created_steps == self.turn.step_log.len()
                        && *step != Step::Cleanup
                    {
                        continue;
                    }
                }
            }
            // CR 603.7a/c: the delayed trigger refers to the objects and choices of the
            // effect that created it.
            let mut base = d.ctx.clone();
            base.source = d.source;
            // "you" in its trigger condition is the player who performs it.
            base.controller = d.performer.unwrap_or(d.controller);
            // "At the beginning of the next turn's upkeep" (see `turn_structure`).
            base.nums.insert(
                crate::turn_structure::DELAYED_CREATED_TURN,
                d.created_turn as i64,
            );
            let left_zone = self.matched_leaving_as_it_entered(&d.trigger, &base, ev);
            if entering_off && !left_zone {
                continue;
            }
            // "Creatures dying don't cause abilities to trigger" (Hushbringer). A delayed
            // triggered ability isn't an ability of the object that is its source (CR
            // 113.7, 603.7e; `delayed-abilities-arent-abilities-of-permanents`).
            if !on_sacrifice(&d.trigger)
                && crate::kw::torpor::suppressed_for(
                    self,
                    ev,
                    None,
                    d.controller,
                    looks_back(&d.trigger, ev),
                    left_zone,
                )
            {
                continue;
            }
            // An intervening "if" (CR 603.4) of an ability that looks back in time (CR
            // 603.10) is checked against the game immediately before the event, as for
            // the abilities of permanents (`Game::eval_intervening`). (Only an event that
            // can be looked back at is looked for one.)
            let intervening = lookback
                .as_ref()
                .and_then(|_| delayed_intervening(&d.trigger, &d.body));
            let matched = match intervening {
                Some((bare, cond)) if looks_back(&bare, ev) => {
                    let mut kept = Vec::new();
                    let infos =
                        self.looking_back_at(&base, |g, c| g.trigger_matches_ctx(&bare, c, ev));
                    for info in infos {
                        let mut c = base.clone();
                        c.event = Some(info.clone());
                        if self.eval_intervening(&cond, &c, true) {
                            kept.push(info);
                        }
                    }
                    kept
                }
                _ if lookback.is_some() && looks_back(&d.trigger, ev) => {
                    self.looking_back_at(&base, |g, c| g.trigger_matches_ctx(&d.trigger, c, ev))
                }
                _ => self.trigger_matches_ctx(&d.trigger, &base, ev),
            };
            let infos = self.tag_triggering_event(&d.trigger, &base, matched, ev);
            if let (
                true,
                true,
                TriggerCond::Where {
                    trigger: inner,
                    cond,
                },
            ) = (d.once, infos.is_empty(), &d.trigger)
            {
                // An intervening "if" is checked again as the ability resolves (CR 603.4):
                // the body is that check. (A condition only in the trigger picks which
                // step it is: "at the beginning of the end step of your next turn".)
                let intervening = matches!(&d.body.effect,
                    Effect::If { cond: c, .. } if format!("{c:?}") == format!("{cond:?}"));
                if matches!(inner.as_ref(), TriggerCond::BeginningOf { .. })
                    && intervening
                    && !self.trigger_matches_ctx(inner, &base, ev).is_empty()
                {
                    spent.push(d.id);
                }
            }
            for info in infos {
                // Stamped with the events that have happened as it triggers, as other
                // triggered abilities are (`first-time-is-about-the-trigger-event`): a
                // one-shot delayed trigger is put among the pending ones only after the
                // whole flush (`fire_once_delayed`), when later events are recorded too.
                let info = self.seen_as_triggered(info);
                if d.once {
                    // CR 801.7: an event outside its controller's range of influence
                    // doesn't trigger it; it waits for the next one.
                    let pending = self.delayed_pending(&d, info.clone());
                    if crate::multiplayer::range::trigger_in_range(self, &pending) {
                        once_matches.push((d.id, info));
                    }
                } else {
                    self.trigger_order += 1;
                    found.push(self.delayed_pending(&d, info));
                }
            }
        }
        self.delayed_triggers.retain(|d| !spent.contains(&d.id));
        // CR 801.7: only events entirely within the controller's range of influence.
        found.retain(|t| crate::multiplayer::range::trigger_in_range(self, t));
        for t in found {
            // CR 605.1b / 605.4a: triggered mana abilities resolve immediately.
            if t.ability.is_mana_ability() {
                self.resolve_trigger_immediately(t);
            } else {
                self.pending_triggers.push(t);
            }
        }
        once_matches
    }

    /// Ends the delayed triggered abilities whose turn is over: those with a stated duration
    /// ("this turn", "until end of turn, whenever ..."; CR 603.7b), and those that can
    /// trigger more than once and state none. They last through every cleanup step of their
    /// turn (CR 514.3a; see `Game::cleanup_actions`). In Grand Melee, "this turn" is the turn
    /// it was created during, among those being taken at the same time (CR 807.4).
    pub(crate) fn end_delayed_triggers_of_past_turns(&mut self) {
        let over: Vec<u32> = self
            .delayed_triggers
            .iter()
            .filter(|d| match d.trigger {
                TriggerCond::ThisTurn(_) => true,
                // "For as long as ...": until its condition is false (see `layers.rs`).
                TriggerCond::UntilYourNextTurn(_) | TriggerCond::ForAsLongAs(..) => false,
                _ => !d.once && !d.for_rest_of_game,
            })
            .filter(|d| !crate::multiplayer::grand_melee::turn_in_progress(self, d.created_turn))
            .map(|d| d.id)
            .collect();
        if !over.is_empty() {
            self.delayed_triggers.retain(|d| !over.contains(&d.id));
        }
    }

    pub(crate) fn delayed_pending(&self, d: &DelayedTrigger, info: EventInfo) -> PendingTrigger {
        // (Batched delayed triggers, `delayed_batches`, trigger as their batch is checked.)
        let info = match info.turn_events_seen {
            Some(_) => info,
            None => self.seen_as_triggered(info),
        };
        let body = match d.performer {
            Some(p) => crate::resolve::performed_by(d.body.clone(), p),
            None => d.body.clone(),
        };
        let mut tr = TriggeredAbility::new(d.trigger.clone(), body.clone());
        // "Until end of turn, whenever a player taps an Island for mana, that player adds
        // an additional {U}" is a mana ability too (CR 605.1b).
        tr.is_mana_ability = is_triggered_mana_ability(&d.trigger, &d.body);
        // It refers to what the links of the ability that created it refer to ("the exiled
        // card", CR 603.7c, 607.2): it has that ability's link, which an ability a copy
        // effect gives has its own of (CR 707.7).
        let ability =
            AbilityDef::with_link(AbilityKind::Triggered(tr), "delayed trigger", d.ctx.link);
        PendingTrigger {
            source: d.source.unwrap_or(ObjectId(0)),
            controller: d.controller,
            ability,
            event: info,
            source_lki: None,
            saved: Some(d.ctx.clone()),
            body: Some(body),
            order: self.trigger_order,
        }
    }

    /// Delayed triggered abilities without a stated duration trigger only once, the next
    /// time their trigger event occurs. If it occurs more than once simultaneously, the
    /// delayed trigger's controller chooses which event causes it to trigger (CR 603.7b).
    fn fire_once_delayed(&mut self, matches: Vec<(u32, EventInfo)>) {
        let mut ids: Vec<u32> = Vec::new();
        for (id, _) in &matches {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        for id in ids {
            let Some(d) = self.delayed_triggers.iter().find(|d| d.id == id).cloned() else {
                continue;
            };
            let infos: Vec<EventInfo> = matches
                .iter()
                .filter(|(i, _)| *i == id)
                .map(|(_, e)| e.clone())
                .collect();
            let pick = if infos.len() > 1 {
                let labels = infos
                    .iter()
                    .map(|e| match (e.object, e.player) {
                        (Some(o), _) => self.describe(o),
                        (None, Some(p)) => format!("{p}"),
                        _ => "event".to_string(),
                    })
                    .collect();
                self.ask_option(
                    d.controller,
                    d.source,
                    "Choose the event that causes the delayed trigger",
                    labels,
                )
            } else {
                0
            };
            self.delayed_triggers.retain(|x| x.id != id);
            self.trigger_order += 1;
            let t = self.delayed_pending(&d, infos[pick.min(infos.len() - 1)].clone());
            self.pending_triggers.push(t);
        }
    }

    /// How many additional times an ability of `src` triggers because of effects such as
    /// "that ability triggers an additional time" (CR 603.2d). Each such effect adds one;
    /// they don't apply to delayed or reflexive triggered abilities. For an event that
    /// looks back in time (a permanent leaving the battlefield, CR 603.10a), the effects
    /// that applied immediately before it count, including those of permanents leaving
    /// at the same time (Teysa Karlov dying with other creatures). An ability whose trigger
    /// event that matched a card put onto the battlefield from another zone is the card
    /// leaving that zone (`base`: the ability's context) isn't caused to trigger by the
    /// permanent entering: "If a permanent entering causes ..." (Panharmonicon, Yarok,
    /// Elesh Norn) doesn't count it (`ability-triggered-cause-is-the-event`). Nor is an ability
    /// that triggers on a card being put into a zone "from anywhere" caused to trigger by the
    /// permanent leaving the battlefield (Gandalf the White): it's never a
    /// leaves-the-battlefield ability (CR 603.6c,
    /// `from-anywhere-isnt-caused-by-leaving-the-battlefield`). A creature dying does cause it
    /// to trigger (Teysa Karlov, Drivnod); as it doesn't look back in time, only the effects
    /// that apply immediately after the event count.
    pub(crate) fn additional_triggers(
        &self,
        src: ObjectId,
        trigger: &TriggerCond,
        base: &Ctx,
        ev: &Event,
        lookback: Option<&LookbackSnapshot>,
    ) -> usize {
        let left_zone = self.matched_leaving_as_it_entered(trigger, base, ev);
        let put_somewhere = matches!(
            ev,
            Event::ZoneChange {
                from: Zone::Battlefield,
                ..
            }
        ) && self.matched_only(trigger, base, ev, puts_from_anywhere);
        let effects: Vec<&(ObjectId, PlayerId, StaticEffect)> = match lookback {
            Some(lb)
                if !put_somewhere
                    && matches!(
                        ev,
                        Event::ZoneChange {
                            from: Zone::Battlefield,
                            ..
                        }
                    ) =>
            {
                lb.additional_triggers.iter().collect()
            }
            _ => self.statics.other.iter().collect(),
        };
        effects
            .into_iter()
            .filter(|(s, c, e)| match e {
                StaticEffect::AdditionalTrigger { sources, cause } => {
                    let ctx = Ctx::new(Some(*s), *c);
                    self.matches(src, sources, &ctx)
                        && cause.as_ref().is_none_or(|cond| {
                            // An ability that triggers on what caused a creature to die
                            // (sacrificing it) doesn't trigger on its dying.
                            !(matches!(**cond, TriggerCond::Dies(_)) && on_sacrifice(trigger))
                                && !self.trigger_matches(cond, *s, *c, ev).is_empty()
                                // The card leaving a zone as it enters isn't a permanent
                                // entering.
                                && !(left_zone && !self.matched_zone_left(cond, &ctx, ev))
                                && !(put_somewhere
                                    && self.matched_only(cond, &ctx, ev, |c| {
                                        matches!(c, TriggerCond::LeavesBattlefield(_))
                                    }))
                        })
                }
                _ => false,
            })
            .count()
    }

    /// Checks one trigger condition against an event. Returns one [`EventInfo`] per time
    /// the ability triggers (CR 603.2c).
    pub fn trigger_matches(
        &self,
        cond: &TriggerCond,
        src: ObjectId,
        ctl: PlayerId,
        ev: &Event,
    ) -> Vec<EventInfo> {
        self.trigger_matches_ctx(cond, &Ctx::new(Some(src), ctl), ev)
    }

    /// As [`Game::trigger_matches`], with a full context (delayed triggers refer to the
    /// targets and variables of the effect that created them).
    pub fn trigger_matches_ctx(
        &self,
        cond: &TriggerCond,
        base: &Ctx,
        ev: &Event,
    ) -> Vec<EventInfo> {
        let mut infos = self.trigger_event_infos(cond, base, ev);
        // Who controlled the event's objects as it triggered: "that player" of "Whenever a
        // creature an opponent controls enters, that player ..." is that opponent even if
        // the creature changes control before the ability resolves
        // (`that-opponent-fixed-as-it-triggers`, `PlayerRef::ControllerAsTriggered`).
        for i in &mut infos {
            i.object_controller = i.object.map(|o| self.obj(o).controller);
            i.other_controller = i.other.map(|o| self.obj(o).controller);
        }
        infos
    }

    /// Whether the condition a trigger event is qualified with holds. "During an opponent's
    /// turn" says when the event happens and names no other party to it, so that opponent may
    /// be out of range (CR 801.7, register `range-combat-conditions-combined`).
    fn qualifier_holds(&self, cond: &Condition, ctx: &Ctx) -> bool {
        if cond.is_opponents_turn() {
            return self.are_opponents(ctx.controller, self.turn.active);
        }
        self.eval_cond(cond, ctx)
    }

    /// The body of [`Game::trigger_matches_ctx`].
    fn trigger_event_infos(&self, cond: &TriggerCond, base: &Ctx, ev: &Event) -> Vec<EventInfo> {
        let src = base.source.unwrap_or(ObjectId(0));
        let ctl = base.controller;
        let ctx = base.clone();
        let one = |info: EventInfo| vec![info];
        let none = Vec::new;
        // Who put counters, what destroyed or countered something.
        if let Some(v) = crate::event_causes::trigger_matches(self, cond, &ctx, ev) {
            return v;
        }
        match (cond, ev) {
            (
                TriggerCond::EntersBattlefield(f),
                Event::ZoneChange {
                    new,
                    to: Zone::Battlefield,
                    cause,
                    by,
                    ..
                },
            ) => {
                if self.matches(*new, f, &ctx) {
                    one(EventInfo {
                        object: Some(*new),
                        player: Some(self.obj(*new).controller),
                        cause: Some(*cause),
                        // The player who put it onto the battlefield (CR 110.2a).
                        caused_by: *by,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            // "Whenever [player] puts [a permanent] onto the battlefield": who put it
            // there, not who controls it (Arboria's ruling).
            (
                TriggerCond::PutOntoBattlefield { who, what },
                Event::ZoneChange {
                    new,
                    to: Zone::Battlefield,
                    from,
                    cause,
                    by: Some(p),
                    ..
                },
            ) if *from != Zone::Battlefield => {
                if self.player_rel_matches(*who, *p, &ctx) && self.matches(*new, what, &ctx) {
                    one(EventInfo {
                        object: Some(*new),
                        player: Some(*p),
                        cause: Some(*cause),
                        caused_by: Some(*p),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::LeavesBattlefield(f),
                Event::ZoneChange {
                    old,
                    new,
                    from: Zone::Battlefield,
                    to,
                    cause,
                    ..
                },
            ) if *to != Zone::Battlefield => {
                if self.matches(*old, f, &ctx) {
                    one(EventInfo {
                        object: Some(*new),
                        lki: Some(*old),
                        player: Some(self.obj(*old).controller),
                        cause: Some(*cause),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::Dies(f),
                Event::ZoneChange {
                    old,
                    new,
                    from: Zone::Battlefield,
                    to: Zone::Graveyard(_),
                    cause,
                    ..
                },
            ) => {
                // CR 700.4: "dies" = put into a graveyard from the battlefield.
                if self.matches(*old, f, &ctx) {
                    one(EventInfo {
                        object: Some(*new),
                        lki: Some(*old),
                        player: Some(self.obj(*old).controller),
                        cause: Some(*cause),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::ZoneChange { filter, from, to },
                Event::ZoneChange {
                    old,
                    new,
                    from: zf,
                    to: zt,
                    cause,
                    ..
                },
            ) => {
                let fm = from.is_none_or(|z| zf.kind() == Some(z));
                let tm = to.is_none_or(|z| zt.kind() == Some(z));
                // CR 603.10a: leaves-the-battlefield and leaves-a-graveyard triggers look
                // back in time at the object as it was before the event, a card leaving a
                // graveyard for the battlefield included ("one or more creature cards leave
                // your graveyard": a God that returns as a noncreature, or Ojer Taq that
                // returns transformed, was a creature card as it left); enters-the-
                // battlefield triggers ("enters from a graveyard") look at the permanent
                // (CR 603.6a), and "put into a graveyard from anywhere" triggers at the
                // card in its new zone, as they're never leaves-the-battlefield abilities
                // (CR 603.6c; see `looks_back`).
                let check = if *to != Some(ZoneKind::Battlefield)
                    && matches!(zf, Zone::Battlefield | Zone::Graveyard(_))
                    && (from.is_some() || looks_back(cond, ev))
                {
                    *old
                } else {
                    *new
                };
                if fm && tm && self.matches(check, filter, &ctx) {
                    // Its player: for an ability that looks back at a permanent that left the
                    // battlefield, the player who controlled it then, as for "leaves the
                    // battlefield" and "dies" (with a limited range of influence the event
                    // happens within a player's range if that player is, CR 801.7a's
                    // example); otherwise the card's owner (CR 108.4a).
                    let player = if check == *old && matches!(zf, Zone::Battlefield) {
                        self.obj(*old).controller
                    } else {
                        self.obj(*old).owner
                    };
                    one(EventInfo {
                        object: Some(*new),
                        lki: Some(*old),
                        player: Some(player),
                        cause: Some(*cause),
                        // An ability that doesn't look back saw the object where it went
                        // (CR 603.10): a range of influence judges it there (CR 801.7a).
                        seen_in_new_zone: if check == *new { vec![*new] } else { vec![] },
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::CastSpell { who, filter }, Event::SpellCast { spell, player, .. }) => {
                if self.player_rel_matches(*who, *player, &ctx)
                    && self.matches(*spell, filter, &ctx)
                {
                    one(EventInfo {
                        object: Some(*spell),
                        spell: Some(*spell),
                        player: Some(*player),
                        spell_targets: self.spell_targets(*spell, filter, &ctx),
                        // The event's amount is the spell's mana value, as the trigger saw
                        // it ("Whenever you cast a spell with mana value equal to the
                        // number of doom counters on ~, ~ deals that much damage",
                        // Imminent Doom: the counters as it triggered, CR 608.2h).
                        amount: self.mana_value_of(*spell) as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::NthSpellCast { who, n }, Event::SpellCast { spell, player, .. }) => {
                let count = self
                    .history
                    .spells_cast
                    .iter()
                    .filter(|(p, _)| p == player)
                    .count() as u32;
                if self.player_rel_matches(*who, *player, &ctx) && count == *n {
                    one(EventInfo {
                        object: Some(*spell),
                        spell: Some(*spell),
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::AbilityActivated {
                    who,
                    source,
                    include_mana,
                },
                Event::AbilityActivated {
                    ability,
                    source: s,
                    player,
                    is_mana,
                },
            ) => {
                if (!is_mana || *include_mana)
                    && self.player_rel_matches(*who, *player, &ctx)
                    && self.matches(*s, source, &ctx)
                {
                    one(EventInfo {
                        object: Some(*s),
                        spell: *ability,
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::Attacks(f),
                Event::AttackersDeclared {
                    attackers,
                    player,
                    as_declared,
                },
            ) => attackers
                .iter()
                .enumerate()
                .filter(|(i, (a, _))| match as_declared.get(*i) {
                    // As it was declared (the same now, as the attack triggers are
                    // detected; it may have changed since for a look-back, CR 608.2i).
                    Some((chars, controller)) => {
                        let view = crate::eval::AsDeclared {
                            id: *a,
                            chars,
                            controller: *controller,
                        };
                        self.matches_view(&view, *a, f, &ctx)
                    }
                    None => self.matches(*a, f, &ctx),
                })
                .map(|(_, x)| x)
                .map(|(a, t)| EventInfo {
                    object: Some(*a),
                    player: match t {
                        Entity::Player(p) => Some(*p),
                        Entity::Object(o) => Some(self.obj(*o).controller),
                    },
                    other: t.object(),
                    objects: attackers.iter().map(|x| x.0).collect(),
                    amount: attackers.len() as i32,
                    ..Default::default()
                })
                .map(|mut e| {
                    if e.player.is_none() {
                        e.player = Some(*player);
                    }
                    e
                })
                .collect(),
            (
                TriggerCond::PlayerAttacks(rel),
                Event::AttackersDeclared {
                    attackers,
                    player,
                    as_declared,
                },
            ) => {
                // CR 508.3d: once for each player one or more of whose creatures were
                // declared as attackers. In a two-player game that's the active player;
                // with shared team turns both teammates attack in the one declaration
                // (CR 805.10a-b), and each is an attacking player (Ever-Watching
                // Threshold in Two-Headed Giant).
                attackers_by_player(attackers, *player, as_declared)
                    .into_iter()
                    .filter(|(p, _)| self.player_rel_matches(*rel, *p, &ctx))
                    .map(|(p, objects)| EventInfo {
                        player: Some(p),
                        amount: objects.len() as i32,
                        objects,
                        attacking_player: Some(p),
                        ..Default::default()
                    })
                    .collect()
            }
            (
                TriggerCond::PlayerAttacked {
                    attacker,
                    defender,
                    with,
                    min,
                },
                Event::AttackersDeclared {
                    attackers,
                    player,
                    as_declared,
                },
            ) => {
                // CR 508.3e: once for each player attacked, by each attacking player
                // (with shared team turns, each teammate whose creatures were declared,
                // CR 805.10a-b).
                let mut out = Vec::new();
                for (ap, mine) in attackers_by_player(attackers, *player, as_declared) {
                    if !self.player_rel_matches(*attacker, ap, &ctx) {
                        continue;
                    }
                    let mut seen = BTreeSet::new();
                    for (a, t) in attackers {
                        if !mine.contains(a) {
                            continue;
                        }
                        let Entity::Player(d) = *t else {
                            continue;
                        };
                        if !seen.insert(d) || !self.player_filter_matches(defender, d, &ctx) {
                            continue;
                        }
                        let objects: Vec<ObjectId> = attackers
                            .iter()
                            .filter(|(a2, t2)| mine.contains(a2) && *t2 == Entity::Player(d))
                            .map(|x| x.0)
                            .collect();
                        let n = objects
                            .iter()
                            .filter(|o| self.matches(**o, with, &ctx))
                            .count() as u32;
                        if n >= (*min).max(1) {
                            out.push(EventInfo {
                                player: Some(d),
                                amount: objects.len() as i32,
                                objects,
                                attacking_player: Some(ap),
                                ..Default::default()
                            });
                        }
                    }
                }
                out
            }
            (TriggerCond::AttacksUnblocked(f), Event::AttackerUnblocked { attacker }) => {
                if self.matches(*attacker, f, &ctx) {
                    // "that player": the defending player (as for "whenever ~ attacks").
                    let c = self.combat.as_ref();
                    one(EventInfo {
                        object: Some(*attacker),
                        player: c.and_then(|c| c.defending_player_of(self, *attacker)),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::Blocks(f), Event::BlockersDeclared { blocks }) => {
                let mut seen = BTreeSet::new();
                blocks
                    .iter()
                    .filter(|(b, _)| self.matches(*b, f, &ctx) && seen.insert(*b))
                    .map(|(b, a)| EventInfo {
                        object: Some(*b),
                        other: Some(*a),
                        ..Default::default()
                    })
                    .collect()
            }
            (TriggerCond::BecomesBlocked(f), Event::BecameBlocked { attacker, blockers }) => {
                if self.matches(*attacker, f, &ctx) {
                    one(EventInfo {
                        object: Some(*attacker),
                        other: blockers.first().copied(),
                        objects: blockers.clone(),
                        // No amount: "whenever one or more creatures you control become
                        // blocked, draw that many cards" counts the creatures (the events
                        // of the batch), not their blockers.
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::BlocksOrBecomesBlocked(f), Event::BlockersDeclared { blocks }) => {
                let mut out = Vec::new();
                let mut seen = BTreeSet::new();
                for (b, a) in blocks {
                    if self.matches(*b, f, &ctx) && seen.insert(*b) {
                        out.push(EventInfo {
                            object: Some(*b),
                            other: Some(*a),
                            ..Default::default()
                        });
                    }
                }
                let mut seen_a = BTreeSet::new();
                for (b, a) in blocks {
                    if self.matches(*a, f, &ctx) && seen_a.insert(*a) && !seen.contains(a) {
                        out.push(EventInfo {
                            object: Some(*a),
                            other: Some(*b),
                            ..Default::default()
                        });
                    }
                }
                out
            }
            // "Becomes blocked" by an effect that names no blocking creature (Curtain of
            // Light, CR 509.1h): it triggers, as the attacker was unblocked (CR 509.3c; the
            // event is emitted only then). Blockers being declared are handled above, and a
            // creature that an effect makes block it or that's put onto the battlefield
            // blocking it by its `BlockAdded` event (combat.rs), so only once.
            (
                TriggerCond::BlocksOrBecomesBlocked(f),
                Event::BecameBlocked { attacker, blockers },
            ) => {
                if blockers.is_empty() && self.matches(*attacker, f, &ctx) {
                    one(EventInfo {
                        object: Some(*attacker),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::DealsDamage {
                    source,
                    to,
                    combat_only,
                },
                Event::Damage {
                    source: s,
                    target,
                    amount,
                    combat,
                },
            ) => {
                if (*combat_only && !combat)
                    || !self.matches(*s, &said_of_source(self, *s, source), &ctx)
                {
                    return none();
                }
                let ok = match (to, target) {
                    (DamageRecipient::Any, _) => true,
                    (DamageRecipient::Player(rel), Entity::Player(p)) => {
                        self.player_rel_matches(*rel, *p, &ctx)
                    }
                    (DamageRecipient::Object(f), Entity::Object(o)) => self.matches(*o, f, &ctx),
                    (DamageRecipient::PlayerOrPlaneswalker(rel), Entity::Player(p)) => {
                        self.player_rel_matches(*rel, *p, &ctx)
                    }
                    (DamageRecipient::PlayerOrPlaneswalker(rel), Entity::Object(o)) => {
                        self.obj(*o).is(CardType::Planeswalker)
                            && self.player_rel_matches(*rel, self.obj(*o).controller, &ctx)
                    }
                    _ => false,
                };
                if ok {
                    one(EventInfo {
                        object: target.object(),
                        other: Some(*s),
                        player: target
                            .player()
                            .or_else(|| target.object().map(|o| self.obj(o).controller)),
                        amount: *amount as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::IsDealtDamage {
                    filter,
                    combat_only,
                },
                Event::Damage {
                    source,
                    target: Entity::Object(o),
                    amount,
                    combat,
                },
            ) => {
                if (!*combat_only || *combat) && self.matches(*o, filter, &ctx) {
                    one(EventInfo {
                        object: Some(*o),
                        other: Some(*source),
                        amount: *amount as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::PlayerDealtDamage { who, combat_only },
                Event::Damage {
                    source,
                    target: Entity::Player(p),
                    amount,
                    combat,
                },
            ) => {
                if (!*combat_only || *combat) && self.player_rel_matches(*who, *p, &ctx) {
                    one(EventInfo {
                        player: Some(*p),
                        other: Some(*source),
                        amount: *amount as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::BeginningOf { step, whose }, Event::StepBegan { step: s, active }) => {
                // (Both combat damage steps are combat damage steps; only the first main
                // phase is a precombat main phase, CR 505.1a: an added main phase is a
                // `Step::PostcombatMain`.)
                let matches_step = s.trigger_step() == *step;
                // With shared team turns, it's the step of each player on the active team
                // ("your upkeep" for a teammate too, CR 805.4d).
                let whose_step = if self.uses_shared_team_turns() {
                    self.active_players()
                        .into_iter()
                        .find(|p| self.player_rel_matches(*whose, *p, &ctx))
                } else {
                    Some(*active).filter(|p| self.player_rel_matches(*whose, *p, &ctx))
                };
                match whose_step {
                    Some(p) if matches_step => one(EventInfo {
                        player: Some(p),
                        ..Default::default()
                    }),
                    _ => none(),
                }
            }
            (TriggerCond::Draws { who }, Event::Drew { player, card, nth }) => {
                if self.player_rel_matches(*who, *player, &ctx) {
                    one(EventInfo {
                        player: Some(*player),
                        object: Some(*card),
                        amount: *nth as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::Discards { who, filter },
                Event::Discarded {
                    player, known, by, ..
                },
            ) => {
                // (A card discarded into a hidden zone: what's known of it, CR 701.9c.)
                if self.player_rel_matches(*who, *player, &ctx)
                    && self.matches(*known, filter, &ctx)
                {
                    one(EventInfo {
                        player: Some(*player),
                        object: Some(*known),
                        caused_by: *by,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::GainsLife { who }, Event::LifeGained { player, amount }) => {
                if self.player_rel_matches(*who, *player, &ctx) {
                    one(EventInfo {
                        player: Some(*player),
                        amount: *amount as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::LosesLife { who }, Event::LifeLost { player, amount }) => {
                if self.player_rel_matches(*who, *player, &ctx) {
                    one(EventInfo {
                        player: Some(*player),
                        amount: *amount as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::CountersPut { filter, kind, each },
                Event::CountersAdded {
                    target: Entity::Object(o),
                    kind: k,
                    n,
                    ..
                },
            ) => {
                // CR 122.6: counters put on a permanent (or as it enters), not on a card.
                if kind.as_ref().is_none_or(|x| x == k)
                    && crate::event_causes::put_on_permanent(self, ev)
                    && self.matches(*o, filter, &ctx)
                {
                    // "Whenever a [kind] counter is put on …" triggers for each counter.
                    let (times, amount) = if *each { (*n, 1) } else { (1, *n as i32) };
                    (0..times)
                        .map(|_| EventInfo {
                            object: Some(*o),
                            amount,
                            counters: vec![(k.clone(), amount.max(0) as u32)],
                            ..Default::default()
                        })
                        .collect()
                } else {
                    none()
                }
            }
            (
                TriggerCond::CountersRemoved { filter, kind, each },
                Event::CountersRemoved {
                    target: Entity::Object(o),
                    kind: k,
                    n,
                    by,
                },
            ) => {
                if kind.as_ref().is_none_or(|x| x == k) && self.matches(*o, filter, &ctx) {
                    // "Whenever a [kind] counter is removed from …" triggers for each
                    // counter.
                    let (times, amount) = if *each { (*n, 1) } else { (1, *n as i32) };
                    (0..times)
                        .map(|_| EventInfo {
                            object: Some(*o),
                            // The player who removed them.
                            player: *by,
                            amount,
                            ..Default::default()
                        })
                        .collect()
                } else {
                    none()
                }
            }
            (
                TriggerCond::BecomesTapped(f),
                Event::Tapped {
                    obj, by, attacking, ..
                },
            ) => {
                if self.matches(*obj, f, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        // The player who tapped it ("whenever you tap ...").
                        player: *by,
                        attack_declaration: *attacking,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::BecomesUntapped(f), Event::Untapped { obj }) => {
                if self.matches(*obj, f, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::BecomesTarget { filter, by },
                Event::BecameTarget {
                    target: Entity::Object(o),
                    by: s,
                    controller,
                },
            ) => {
                // "A creature you control" is a permanent, not a creature card in a graveyard
                // or a creature spell that became a target (CR 109.2).
                if crate::target_rules::described_object(self, *o, filter, &ctx)
                    && self.player_rel_matches(*by, *controller, &ctx)
                {
                    one(EventInfo {
                        object: Some(*o),
                        spell: Some(*s),
                        player: Some(*controller),
                        spell_targets: vec![Entity::Object(*o)],
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            // CR 603.10a: abilities that trigger when a player sacrifices a permanent look
            // back in time, so they're detected on the zone change itself (whose look-back
            // snapshot includes the sacrificed permanent's own abilities).
            (
                TriggerCond::Sacrificed(f),
                Event::ZoneChange {
                    old,
                    new,
                    from: Zone::Battlefield,
                    cause: crate::events::MoveCause::Sacrifice,
                    by: Some(player),
                    ..
                },
            ) => {
                if self.matches(*old, f, &ctx) {
                    one(EventInfo {
                        object: Some(*new),
                        lki: Some(*old),
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::YouSacrifice(f),
                Event::ZoneChange {
                    old,
                    new,
                    from: Zone::Battlefield,
                    cause: crate::events::MoveCause::Sacrifice,
                    by: Some(player),
                    ..
                },
            ) => {
                if *player == ctl && self.matches(*old, f, &ctx) {
                    one(EventInfo {
                        object: Some(*new),
                        lki: Some(*old),
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::SpellCopied { who, filter }, Event::SpellCopied { spell, player }) => {
                if self.player_rel_matches(*who, *player, &ctx)
                    && self.matches(*spell, filter, &ctx)
                {
                    one(EventInfo {
                        object: Some(*spell),
                        spell: Some(*spell),
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::PlayerAction { name, who },
                Event::Custom {
                    name: n,
                    player: Some(player),
                    obj,
                    amount,
                },
            ) => {
                if n == name && self.player_rel_matches(*who, *player, &ctx) {
                    one(EventInfo {
                        object: *obj,
                        player: Some(*player),
                        amount: *amount,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            // Player actions reported by their own events: "whenever you become the
            // monarch" (CR 726.1), "take the initiative" (CR 727.1), "shuffle".
            (
                TriggerCond::PlayerAction { name, who },
                Event::BecameMonarch { player }
                | Event::TookInitiative { player }
                | Event::Shuffled { player },
            ) => {
                let n = match ev {
                    Event::BecameMonarch { .. } => "monarch",
                    Event::TookInitiative { .. } => "initiative",
                    _ => "shuffle",
                };
                if n == name && self.player_rel_matches(*who, *player, &ctx) {
                    one(EventInfo {
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            // CR 700.14: one "expend" event per total reached by a spell's mana payment.
            (
                TriggerCond::Expend { who, n },
                Event::Custom {
                    name,
                    player: Some(player),
                    amount,
                    ..
                },
            ) => {
                if name == "expend"
                    && *amount == *n as i32
                    && self.player_rel_matches(*who, *player, &ctx)
                {
                    one(EventInfo {
                        player: Some(*player),
                        amount: *amount,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::TokenCreated(f), Event::TokenCreated { obj, creator }) => {
                if self.matches(*obj, f, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(*creator),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::LandPlayed { who, filter }, Event::LandPlayed { player, land }) => {
                if self.player_rel_matches(*who, *player, &ctx) && self.matches(*land, filter, &ctx)
                {
                    one(EventInfo {
                        object: Some(*land),
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::ManaAbilityResolves(filter),
                Event::Custom {
                    name,
                    obj: Some(obj),
                    player: Some(player),
                    amount,
                },
            ) if name == crate::casting::MANA_ABILITY_RESOLVED => {
                if self.matches(*obj, filter, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(*player),
                        amount: *amount,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::TappedForMana { who, filter },
                Event::TappedForMana { obj, player, mana },
            ) => {
                if self.player_rel_matches(*who, *player, &ctx) && self.matches(*obj, filter, &ctx)
                {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(*player),
                        amount: mana.len() as i32,
                        mana: mana.clone(),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::TappedForManaOfType {
                    who,
                    filter,
                    mana: ty,
                },
                Event::TappedForMana { obj, player, mana },
            ) => {
                // CR 106.12a: "tapped for mana of a specified type" triggers only if that
                // type of mana was produced.
                if mana.contains(ty)
                    && self.player_rel_matches(*who, *player, &ctx)
                    && self.matches(*obj, filter, &ctx)
                {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(*player),
                        amount: mana.len() as i32,
                        mana: mana.clone(),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::Cycled { who, filter },
                Event::Cycled {
                    player,
                    card,
                    x,
                    ability,
                },
            ) => {
                if self.player_rel_matches(*who, *player, &ctx) && self.matches(*card, filter, &ctx)
                {
                    one(EventInfo {
                        object: Some(*card),
                        spell: *ability,
                        player: Some(*player),
                        amount: x.unwrap_or(0),
                        amounts: x.iter().copied().collect(),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            // "Whenever [a player] searches their library" / "you search your library":
            // searching another player's library doesn't count.
            (TriggerCond::Searched(rel), Event::Searched { player, library }) => {
                if player == library && self.player_rel_matches(*rel, *player, &ctx) {
                    one(EventInfo {
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::TurnedFaceUp(f), Event::TurnedFaceUp { obj, by }) => {
                let f = crate::facedown::turned_face_up_filter(f);
                if self.matches(*obj, &f, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        player: *by,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::Transforms(f), Event::Transformed { obj }) => {
                if self.matches(*obj, f, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::ControlChanged(f), Event::ControlChanged { obj, to, .. }) => {
                if self.matches(*obj, f, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(*to),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::PlayerLoses, Event::PlayerLost { player }) => one(EventInfo {
                player: Some(*player),
                ..Default::default()
            }),
            (TriggerCond::RollDie(rel), Event::DieRolled { player, result, .. }) => {
                if self.player_rel_matches(*rel, *player, &ctx) {
                    one(EventInfo {
                        player: Some(*player),
                        amount: *result as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::FlipCoin(rel),
                Event::CoinFlipped {
                    player, won, lost, ..
                },
            ) => {
                if self.player_rel_matches(*rel, *player, &ctx) {
                    // 1: won the flip; 0: lost it; -1: a flip with no winner or loser
                    // (CR 705.2).
                    let amount = if *won {
                        1
                    } else if *lost {
                        0
                    } else {
                        -1
                    };
                    one(EventInfo {
                        player: Some(*player),
                        amount,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::Mills(rel), Event::Milled { player, cards }) => {
                if self.player_rel_matches(*rel, *player, &ctx) {
                    one(EventInfo {
                        player: Some(*player),
                        objects: cards.clone(),
                        amount: cards.len() as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::CommitCrime(rel), Event::CrimeCommitted { player }) => {
                if self.player_rel_matches(*rel, *player, &ctx) {
                    one(EventInfo {
                        player: Some(*player),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::DayNightChanges, Event::DayNightChanged { .. }) => {
                one(EventInfo::default())
            }
            (TriggerCond::PhasesOut(f), Event::PhasedOut { obj }) => {
                if self.matches(*obj, f, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(self.obj(*obj).controller),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            // "Becomes unattached from a permanent": not from a player (MUTATION.md M2).
            (TriggerCond::BecomesUnattached(f), Event::Unattached { obj, from }) => {
                if from.object().is_some() && self.matches(*obj, f, &ctx) {
                    one(EventInfo {
                        object: from.object(),
                        other: Some(*obj),
                        player: from.player(),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            // A permanent leaving the battlefield is no longer controlled by anyone: its
            // controller loses control of it (Khârn the Betrayer, Seraph rulings),
            // looking back in time (CR 603.10a, 603.10d).
            (
                TriggerCond::LoseControl(f),
                Event::ZoneChange {
                    old,
                    from: Zone::Battlefield,
                    to,
                    ..
                },
            ) if *to != Zone::Battlefield => {
                if self.obj(*old).controller == ctl && self.matches(*old, f, &ctx) {
                    one(EventInfo {
                        object: Some(*old),
                        lki: Some(*old),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::LoseControl(f), Event::ControlChanged { obj, from, to }) => {
                // Judged as it was before (CR 603.10d): yours, so within your range whoever
                // controls it now (CR 801.7a).
                let mut before = ctx.clone();
                before.ignore_range = true;
                if *from == ctl && self.matches(*obj, f, &before) {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(*to),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::AbilityResolved {
                    source: f,
                    final_chapter,
                },
                Event::AbilityResolved {
                    ability, source, ..
                },
            ) => {
                let chapter_ok = !*final_chapter || {
                    let final_n = crate::saga::final_chapter(self.obj(*source));
                    match self.obj(*ability).stack.as_deref().map(|s| &s.kind) {
                        Some(StackKind::Triggered { ability: a, .. }) => match &a.kind {
                            AbilityKind::Triggered(t) => match &t.trigger {
                                TriggerCond::Custom(n) => {
                                    n.strip_prefix("chapter:").is_some_and(|ns| {
                                        ns.split(',')
                                            .any(|x| x.trim().parse::<u32>().ok() == final_n)
                                    })
                                }
                                _ => false,
                            },
                            _ => false,
                        },
                        _ => false,
                    }
                };
                if chapter_ok && self.matches(*source, f, &ctx) {
                    one(EventInfo {
                        object: Some(self.current(*source)),
                        lki: Some(*source),
                        other: Some(*ability),
                        player: Some(self.obj(*ability).controller),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::SpellCountered(f), Event::Countered { what, .. }) => {
                if self.obj(*what).kind != ObjKind::StackAbility && self.matches(*what, f, &ctx) {
                    one(EventInfo {
                        object: Some(self.current(*what)),
                        lki: Some(*what),
                        spell: Some(*what),
                        player: Some(self.obj(*what).controller),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::AbilityTriggered { cause, source }, ev) => {
                // CR 603.3b: an ability that triggers on another ability triggering. The
                // other ability's trigger event must be of the stated kind. It triggered
                // even if it was then removed for want of a legal target (603.3d).
                let Some((ability, s)) = ability_that_triggered(self, ev) else {
                    return none();
                };
                let (ability, s) = (&ability, &s);
                let Some(si) = self.obj(*ability).stack.as_deref() else {
                    return none();
                };
                let StackKind::Triggered { ability: a, .. } = &si.kind else {
                    return none();
                };
                let AbilityKind::Triggered(_) = &a.kind else {
                    return none();
                };
                let info = si.event.clone().unwrap_or_default();
                // The event that made it trigger, whatever the wording of its trigger
                // condition ("enters or attacks", "enters, if ...", "enters from a
                // graveyard").
                use crate::events::TriggeringEvent as E;
                let cause_ok = match (&**cause, info.triggered_by) {
                    // The permanent that entered (an ability triggering on a zone change
                    // also records the card it was in the zone it came from), as it entered
                    // (CR 603.2: the ability triggered then; it may have left since, even
                    // the game with its owner, CR 800.4a).
                    (TriggerCond::EntersBattlefield(f), Some(E::Entered)) => info
                        .object
                        .is_some_and(|o| match self.matched_as_entered(o, f, &ctx) {
                            Some((m, _)) => m,
                            None => self.matches(o, f, &ctx),
                        }),
                    // The attacking creature.
                    (TriggerCond::Attacks(f), Some(E::Attacked)) => {
                        info.object.is_some_and(|o| self.matches(o, f, &ctx))
                    }
                    // The permanent as it last existed on the battlefield.
                    (TriggerCond::LeavesBattlefield(f), Some(E::LeftBattlefield { .. }))
                    | (TriggerCond::Dies(f), Some(E::LeftBattlefield { died: true })) => info
                        .lki
                        .or(info.object)
                        .is_some_and(|o| self.matches(o, f, &ctx)),
                    // (Every compiled cause is one of those.)
                    _ => false,
                };
                if cause_ok && self.matches(*s, source, &ctx) {
                    one(EventInfo {
                        object: info.object,
                        // The creature that died as it last existed (its controller then
                        // decides whether the event is within a range of influence, CR
                        // 801.7; MUTATION.md M1).
                        lki: info.lki,
                        spell: Some(*ability),
                        player: Some(self.obj(*ability).controller),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (TriggerCond::AnyOf(conds), ev) => {
                // CR 603.2c: one event triggers the ability only once.
                for (i, c) in conds.iter().enumerate() {
                    let v = self.trigger_matches_ctx(c, base, ev);
                    if !v.is_empty() {
                        return v
                            .into_iter()
                            .map(|info| EventInfo {
                                alternative: u8::try_from(i).ok(),
                                ..info
                            })
                            .collect();
                    }
                }
                none()
            }
            (TriggerCond::Where { trigger, cond }, ev) => self
                .trigger_matches_ctx(trigger, base, ev)
                .into_iter()
                .filter_map(|mut info| {
                    let mut c = base.clone();
                    c.event = Some(info.clone());
                    if !self.qualifier_holds(cond, &c) {
                        return None;
                    }
                    // "Enchanted player's upkeep": the player whose step it is.
                    if let Some(p) = crate::teams::named_step_player(self, trigger, cond, &c) {
                        info.player = Some(p);
                    }
                    Some(info)
                })
                .collect(),
            // "The first time [A] or [one or more B] ... each turn" is detected per batch
            // of simultaneous events, as a whole (`first_time_over_batched`).
            (TriggerCond::FirstTimeEachTurn(_), _) if first_time_over_batched(cond).is_some() => {
                none()
            }
            (TriggerCond::FirstTimeEachTurn(inner), ev) => {
                let v = self.trigger_matches_ctx(inner, base, ev);
                if v.is_empty() {
                    return v;
                }
                // The current event is the last one recorded in `turn_events`; an earlier
                // matching event this turn means this isn't the first time. For events of
                // players ("their first spell each turn") it must be the same player.
                fn player_event(c: &TriggerCond) -> bool {
                    match c {
                        TriggerCond::Where { trigger, .. } => player_event(trigger),
                        TriggerCond::CastSpell { .. }
                        | TriggerCond::NthSpellCast { .. }
                        | TriggerCond::SpellCopied { .. }
                        | TriggerCond::GainsLife { .. }
                        | TriggerCond::LosesLife { .. }
                        | TriggerCond::Draws { .. }
                        | TriggerCond::Discards { .. }
                        | TriggerCond::PlayerAttacks(_) => true,
                        // "Deals combat damage to a player for the first time each turn"
                        // (Raphael, Tag Team Tough; interpretation
                        // `damage-to-a-player-for-the-first-time-is-by-player`). ("To one or
                        // more players" is a batch, Stensia.)
                        TriggerCond::DealsDamage {
                            to: DamageRecipient::Player(_),
                            ..
                        } => true,
                        _ => false,
                    }
                }
                let per_player = player_event(inner);
                let who = v[0].player;
                let n = self.turn_events.len().saturating_sub(1);
                let earlier = self.turn_events[..n].iter().any(|e| {
                    self.trigger_matches_ctx(inner, base, e)
                        .iter()
                        .any(|i| !per_player || i.player == who)
                });
                if earlier {
                    none()
                } else {
                    v.into_iter().take(1).collect()
                }
            }
            // Detected per batch of simultaneous events (see `check_batch_triggers`).
            (TriggerCond::Batched { .. }, _) => none(),
            (
                TriggerCond::AttachChanged {
                    attached: true,
                    obj,
                    other,
                },
                Event::Attached {
                    obj: o,
                    to: Entity::Object(t),
                },
            )
            | (
                TriggerCond::AttachChanged {
                    attached: false,
                    obj,
                    other,
                },
                Event::Unattached {
                    obj: o,
                    from: Entity::Object(t),
                },
            ) => {
                if self.matches(*o, obj, &ctx) && self.matches(*t, other, &ctx) {
                    one(EventInfo {
                        object: Some(*o),
                        other: Some(*t),
                        player: Some(self.obj(*t).controller),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::CounterThreshold { filter, kind, n },
                Event::CountersAdded {
                    target: Entity::Object(o),
                    kind: k,
                    n: added,
                    ..
                },
            ) => {
                // CR 122.7: fewer than N before the counters were put on it, N or more after.
                let after = self.obj(*o).counter(k);
                let before = after.saturating_sub(*added);
                if k == kind && before < *n && after >= *n && self.matches(*o, filter, &ctx) {
                    one(EventInfo {
                        object: Some(*o),
                        amount: *n as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::Phases {
                    phased_in: true,
                    filter,
                },
                Event::PhasedIn { obj },
            )
            | (
                TriggerCond::Phases {
                    phased_in: false,
                    filter,
                },
                Event::PhasedOut { obj },
            ) => {
                if self.matches(*obj, filter, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(self.obj(*obj).controller),
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            (
                TriggerCond::DealtExcessDamage {
                    filter,
                    noncombat_only,
                },
                Event::ExcessDamage {
                    obj,
                    amount,
                    combat,
                },
            ) => {
                if !(*noncombat_only && *combat) && self.matches(*obj, filter, &ctx) {
                    one(EventInfo {
                        object: Some(*obj),
                        player: Some(self.obj(*obj).controller),
                        amount: *amount as i32,
                        ..Default::default()
                    })
                } else {
                    none()
                }
            }
            // Removed in the cleanup step; until then it's the inner condition.
            // Removed as its controller's next turn begins.
            (
                TriggerCond::ThisTurn(inner)
                | TriggerCond::UntilYourNextTurn(inner)
                | TriggerCond::ThisCombat(inner),
                ev,
            ) => self.trigger_matches_ctx(inner, base, ev),
            // While its condition holds (once false, it's removed, see `layers.rs`).
            (TriggerCond::ForAsLongAs(inner, cond), ev) => {
                if self.eval_cond(cond, base) {
                    self.trigger_matches_ctx(inner, base, ev)
                } else {
                    none()
                }
            }
            (TriggerCond::Noncombat(inner), Event::Damage { combat: false, .. }) => {
                self.trigger_matches_ctx(inner, base, ev)
            }
            (TriggerCond::Noncombat(_), _) => none(),
            (TriggerCond::Custom(name), ev) => {
                crate::custom::custom_trigger(self, name, src, ctl, ev)
            }
            // Combat trigger conditions (CR 506.5–6, 508.3, 509.3) and blocks added by
            // effects (CR 509.3, 509.4) live in combat.rs.
            (cond, ev) => {
                crate::combat::combat_trigger_matches(self, cond, &ctx, ev).unwrap_or_default()
            }
        }
    }

    /// Checks state triggers (CR 603.8).
    pub fn check_state_triggers(&mut self) {
        if self.dirty {
            self.recompute();
        }
        let mut found = Vec::new();
        let mut of_objects = Vec::new();
        for (src, ctl, a) in self.current_trigger_sources() {
            let AbilityKind::Triggered(t) = &a.kind else {
                continue;
            };
            if matches!(t.trigger, TriggerCond::StateOf(_)) {
                of_objects.push((src, ctl, a.clone()));
                continue;
            }
            let TriggerCond::State(c) = &t.trigger else {
                continue;
            };
            // Doesn't trigger again until it has resolved / left the stack.
            let key = state_trigger_key(src, &a);
            if self.state_triggers_active.contains(&key) {
                continue;
            }
            let ctx = Ctx::new(Some(src), ctl);
            // CR 607.5a: a trigger condition with an undefined choice in it ("no
            // permanents of the chosen color" when no color was chosen) never holds.
            if crate::choices::condition_refers_to_undefined_choice(c, self.source_choices(&ctx)) {
                continue;
            }
            if self.eval_cond(c, &ctx) {
                // CR 603.4: with an intervening "if" clause, it triggers only if that
                // condition is true too (Lurking Jackals' "if this permanent is an
                // enchantment" once it has become a creature).
                if let Some(i) = &t.intervening_if {
                    if !self.eval_cond(i, &ctx) {
                        continue;
                    }
                }
                let t = self.state_triggered(src, ctl, &a, EventInfo::default());
                found.extend(t);
            }
        }
        self.pending_triggers.extend(found);
        if !of_objects.is_empty() {
            self.check_state_triggers_of_objects(of_objects);
        }
    }

    /// The game state is about to change again without the settle loop having seen it: state
    /// triggers trigger on it all the same (CR 603.8, "as soon as the game state matches the
    /// condition"). What was attached to an object that has left is unattached in it (CR
    /// 701.3d).
    pub(crate) fn momentary_state(&mut self) {
        if self.result.is_none() {
            crate::attach::detach_orphans(self);
            let before = crate::settle_export::pending_orders(self);
            self.check_state_triggers();
            crate::settle_export::after_momentary_state(self, &before);
        }
    }

    /// [`TriggerCond::StateOf`]: a state trigger about one of the permanents in the state (CR
    /// 603.8). However many there are, the ability doesn't trigger again until it has left the
    /// stack. If several are in the state as it triggers, its controller chooses which one it
    /// is about (register `state-trigger-one-at-a-time`).
    fn check_state_triggers_of_objects(&mut self, sources: Vec<(ObjectId, PlayerId, Ability)>) {
        for (src, ctl, a) in sources {
            let AbilityKind::Triggered(t) = &a.kind else {
                continue;
            };
            let TriggerCond::StateOf(f) = &t.trigger else {
                continue;
            };
            let key = state_trigger_key(src, &a);
            if self.state_triggers_active.contains(&key) {
                continue;
            }
            let about = |o: ObjectId| EventInfo {
                object: Some(o),
                ..Default::default()
            };
            let ctx = Ctx::new(Some(src), ctl);
            let mut objs = self.objects_matching(f, &ctx);
            // CR 603.4: an intervening "if" clause must hold as it triggers.
            if let Some(i) = &t.intervening_if {
                objs.retain(|o| {
                    let mut c = ctx.clone();
                    c.event = Some(about(*o));
                    self.eval_cond(i, &c)
                });
            }
            let obj = match objs[..] {
                [] => continue,
                [o] => o,
                _ => {
                    let labels = objs.iter().map(|o| self.describe(*o)).collect();
                    let prompt = "Choose the permanent the ability triggers for";
                    let k = self.ask_option(ctl, Some(src), prompt, labels);
                    objs[k.min(objs.len() - 1)]
                }
            };
            let t = self.state_triggered(src, ctl, &a, about(obj));
            self.pending_triggers.extend(t);
        }
    }

    /// The state trigger `a` of `src` triggers (CR 603.8), with `event` saying what about. It
    /// can't trigger again until it has left the stack ([`Game::state_trigger_gone`]). Effects
    /// may have it trigger additional times (CR 603.2d; Delney, Streetwise Lookout); not those
    /// about an event that causes an ability to trigger (Panharmonicon), since it triggers on
    /// a state "rather than triggering when an event occurs" (CR 603.8).
    fn state_triggered(
        &mut self,
        src: ObjectId,
        ctl: PlayerId,
        a: &Ability,
        event: EventInfo,
    ) -> Vec<PendingTrigger> {
        self.state_triggers_active.insert(state_trigger_key(src, a));
        let additional = self
            .statics
            .other
            .iter()
            .filter(|(s, c, e)| match e {
                StaticEffect::AdditionalTrigger {
                    sources,
                    cause: None,
                } => self.matches(src, sources, &Ctx::new(Some(*s), *c)),
                _ => false,
            })
            .count();
        // Its trigger time (CR 603.8): the period of its "for as long as" durations starts
        // then (CR 611.2b; `duration_windows::start`).
        let event = self.stamped_now(event);
        let source_lki = Some(Box::new(self.obj(src).chars.clone()));
        (0..=additional)
            .map(|_| {
                self.trigger_order += 1;
                PendingTrigger {
                    source: src,
                    controller: ctl,
                    ability: a.clone(),
                    event: event.clone(),
                    source_lki: source_lki.clone(),
                    saved: None,
                    body: None,
                    order: self.trigger_order,
                }
            })
            .collect()
    }

    /// Puts all waiting triggered abilities on the stack in APNAP order, each player
    /// ordering their own (CR 603.3b).
    pub fn put_triggers_on_stack(&mut self) {
        let pending = std::mem::take(&mut self.pending_triggers);
        if pending.is_empty() {
            return;
        }
        // CR 800.4d: those a player who has left the game would control aren't put on the
        // stack (they triggered all the same, CR 603.2).
        let (gone, pending): (Vec<PendingTrigger>, Vec<PendingTrigger>) = pending
            .into_iter()
            .partition(|t| !self.player(t.controller).in_game());
        if !gone.is_empty() {
            for t in gone {
                self.trigger_not_put_on_stack(t);
            }
            self.flush_events();
        }
        // First part: those whose trigger condition isn't another ability triggering. Any of
        // the others already waiting (one that triggered on an ability that was never put
        // on the stack) go in the second part.
        let (second, first): (Vec<PendingTrigger>, Vec<PendingTrigger>) = pending
            .into_iter()
            .partition(|t| triggers_on_an_ability_triggering(&t.ability));
        self.pending_triggers.extend(second);
        self.put_in_apnap_order(first);
        // CR 603.3b, second part: the abilities that trigger on another ability triggering
        // (Historian's Boon, Strict Proctor, Aboleth Spawn, Firebender Ascension). The
        // engine sees them trigger as that ability is put on the stack (or removed from it
        // for want of a legal target, 603.3d, or not put there because its controller left
        // the game, 800.4d): those that functioned as it triggered (`EventInfo::seen_by`). So
        // they're waiting now: each player in APNAP order puts theirs on the stack before
        // state-based actions are checked again.
        // Abilities that triggered on anything else meanwhile (an ability becoming the
        // target of one being put on the stack: ward, heroic) wait for that check ("then
        // abilities that triggered during this process go on the stack").
        for _ in 0..100 {
            let (second, rest): (Vec<PendingTrigger>, Vec<PendingTrigger>) =
                std::mem::take(&mut self.pending_triggers)
                    .into_iter()
                    .partition(|t| triggers_on_an_ability_triggering(&t.ability));
            self.pending_triggers = rest;
            if second.is_empty() {
                break;
            }
            self.put_in_apnap_order(second);
        }
    }

    /// Puts `pending` on the stack: each player (with shared team turns, each team) in APNAP
    /// order puts theirs in the order they choose (CR 603.3b, 805.7).
    fn put_in_apnap_order(&mut self, pending: Vec<PendingTrigger>) {
        // CR 603.3b, 805.7: each player (with shared team turns, each team) in APNAP order.
        for (p, members) in self.trigger_groups() {
            let mut mine: Vec<PendingTrigger> = pending
                .iter()
                .filter(|t| members.contains(&t.controller))
                .cloned()
                .collect();
            if mine.is_empty() {
                continue;
            }
            mine.sort_by_key(|t| t.order);
            let order = if mine.len() > 1 {
                let names: Vec<String> = mine
                    .iter()
                    .map(|t| {
                        crate::prompts::ability(&self.obj(t.source).chars.name, &t.ability.text)
                    })
                    .collect();
                self.ask_order(
                    p,
                    "Order triggered abilities (first = bottom of stack)",
                    names,
                )
            } else {
                vec![0]
            };
            for i in order {
                self.put_trigger_on_stack(mine[i].clone());
            }
        }
        // Triggers controlled by players who left the game aren't put on the stack (CR
        // 800.4d; `put_triggers_on_stack` took them out).
    }

    /// CR 603.2, 800.4d: `t` triggered, but isn't put on the stack because the player who
    /// would control it has left the game. Abilities that trigger on an ability triggering
    /// see it all the same: its last known information is kept as an ability object out of
    /// every zone (as it would have been put on the stack, with no modes or targets chosen)
    /// and reported by [`TRIGGERED_ABILITY_NOT_PUT_ON_STACK`] (the events are processed
    /// with the next ones).
    pub(crate) fn trigger_not_put_on_stack(&mut self, t: PendingTrigger) {
        let id = crate::stack::create_stack_ability(
            self,
            t.source,
            t.controller,
            t.ability.clone(),
            StackKind::Triggered {
                source: t.source,
                ability: t.ability.clone(),
            },
            Some(t.event.clone()),
            t.source_lki.clone(),
        );
        self.stack.retain(|x| *x != id);
        self.objects[id.0 as usize].zone = Zone::Nowhere;
        self.state_trigger_gone(id);
        // No modes or targets were chosen for it (CR 603.3c): one with none to choose is
        // complete as it is; one that needed them has none (a copy of it does nothing, like
        // a copy of one removed for want of a target; interpretation
        // `copy-of-a-trigger-never-put-on-the-stack`).
        let body = t.body.clone().unwrap_or_else(|| match &t.ability.kind {
            AbilityKind::Triggered(tr) => tr.body.clone(),
            _ => Body::default(),
        });
        if body.modal.is_none() && body.targets.is_empty() {
            if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
                si.chosen = vec![ChosenMode {
                    mode: None,
                    targets: vec![],
                    divided: vec![],
                    target_players: vec![],
                    target_types: vec![],
                }];
            }
        }
        if let Some(saved) = t.saved {
            self.saved_ctx.insert(id, saved);
        }
        self.emit(Event::Custom {
            name: TRIGGERED_ABILITY_NOT_PUT_ON_STACK.into(),
            player: Some(t.controller),
            obj: Some(id),
            amount: 0,
        });
    }

    /// CR 603.8: the ability `id`, if it's a state trigger, has left the stack (or isn't put
    /// there; register `state-trigger-never-put-on-the-stack-triggers-again`), so that ability
    /// can trigger again. A copy of one didn't trigger (CR 707.10), so its leaving the stack
    /// changes nothing.
    pub(crate) fn state_trigger_gone(&mut self, id: ObjectId) {
        if let Some(key) = self.triggered_key(id) {
            self.state_trigger_instance_gone(key, Some(id));
        }
    }

    /// An instance of the state trigger `key` (its source and ability), the object `id` if it
    /// was put on the stack, is gone: the ability can trigger again, unless another instance
    /// of it still waits (it triggered additional times, CR 603.2d).
    pub(crate) fn state_trigger_instance_gone(
        &mut self,
        key: (ObjectId, u64),
        id: Option<ObjectId>,
    ) {
        if self.state_triggers_active.contains(&key) && !self.state_trigger_waits(key, id) {
            self.state_triggers_active.remove(&key);
        }
    }

    /// Whether an instance of the state trigger `key` other than the object `but` waits to be
    /// put on the stack or is on it (in Grand Melee, on any turn marker's, CR 807.5).
    fn state_trigger_waits(&self, key: (ObjectId, u64), but: Option<ObjectId>) -> bool {
        let elsewhere = crate::multiplayer::grand_melee::other_stacks(self);
        self.pending_triggers
            .iter()
            .any(|t| state_trigger_key(t.source, &t.ability) == key)
            || (self.stack.iter().copied().chain(elsewhere))
                .any(|s| Some(s) != but && self.triggered_key(s) == Some(key))
    }

    /// The source and ability of the triggered ability `id`, if it triggered: a copy of one
    /// (CR 707.10), whose window starts as it's put onto the stack, didn't.
    fn triggered_key(&self, id: ObjectId) -> Option<(ObjectId, u64)> {
        let si = self.obj(id).stack.as_deref()?;
        match &si.kind {
            StackKind::Triggered { source, ability } if si.window.from.is_none() => {
                Some(state_trigger_key(*source, ability))
            }
            _ => None,
        }
    }

    fn put_trigger_on_stack(&mut self, t: PendingTrigger) {
        // CR 807.5b: in Grand Melee, which turn marker's stack it goes on.
        let back = crate::multiplayer::grand_melee::trigger_stack(self, t.controller, &t.event);
        self.put_trigger_on_this_stack(t);
        if let Some(b) = back {
            crate::multiplayer::grand_melee::switch_to(self, b);
        }
    }

    fn put_trigger_on_this_stack(&mut self, t: PendingTrigger) {
        let body = t.body.clone().unwrap_or_else(|| match &t.ability.kind {
            AbilityKind::Triggered(tr) => tr.body.clone(),
            _ => Body::default(),
        });
        let mut ctx = t
            .saved
            .clone()
            .unwrap_or_else(|| Ctx::new(Some(t.source), t.controller));
        ctx.controller = t.controller;
        ctx.event = Some(t.event.clone());
        ctx.ability_uid = t.ability.uid;
        ctx.link = t.ability.link;
        // CR 107.3m, 702.37f, 702.168e: an enters (or "turned face up") ability uses the X
        // of its spell (or of the cost paid to turn it face up), also for its targets ("up
        // to X target creatures").
        let etb_cast = if t.saved.is_none() {
            crate::object::etb_trigger_cast_info(self, &t)
        } else {
            None
        };
        // CR 107.3e: an ability that triggers on cycling a card ("When you cycle this card,
        // destroy up to X target artifacts") refers to the X of the cycling ability's cost.
        // If that cost has no X, neither does the event: an X the trigger doesn't define is
        // chosen for it (CR 107.3f; Decree of Justice's "you may pay {X}").
        let cycled_x = match &t.ability.kind {
            AbilityKind::Triggered(tr) if matches!(tr.trigger, TriggerCond::Cycled { .. }) => {
                t.event.amounts.first().copied()
            }
            _ => None,
        };
        // CR 107.3i: "When you cast this spell, ... X ..." uses the spell's X.
        let cast_self_x = match &t.ability.kind {
            AbilityKind::Triggered(tr)
                if matches!(
                    tr.trigger,
                    TriggerCond::CastSpell {
                        filter: Filter::Source,
                        ..
                    }
                ) =>
            {
                self.obj(t.source).stack.as_deref().and_then(|si| si.x)
            }
            _ => None,
        };
        if let Some(x) = cycled_x
            .or_else(|| etb_cast.as_ref().and_then(|ci| ci.x))
            .or(cast_self_x)
        {
            ctx.x = x;
        }
        // CR 107.3f: an X its targets depend on is chosen now (Relentless Dead).
        let x_known = cycled_x
            .or(cast_self_x)
            .or_else(|| etb_cast.as_ref().and_then(|ci| ci.x))
            .is_some();
        let chosen_x = if t.saved.is_none() && !x_known {
            crate::trigger_x::choose_before_targets(self, &body, &mut ctx)
        } else {
            None
        };
        let id = crate::stack::create_stack_ability(
            self,
            t.source,
            t.controller,
            t.ability.clone(),
            StackKind::Triggered {
                source: t.source,
                ability: t.ability.clone(),
            },
            Some(t.event.clone()),
            t.source_lki.clone(),
        );
        // CR 603.3c–d: choose modes and targets; if targets can't be chosen, remove it.
        if !self.choose_modes_and_targets(id, &body, &mut ctx) {
            // (Modes already chosen for it stay chosen: whoever chose them faced a dilemma,
            // CR 700.17, register `who-faces-a-dilemma`. It's "simply removed", CR 603.3d,
            // not reversed as an illegal action is, CR 734.1.)
            self.stack.retain(|x| *x != id);
            self.objects[id.0 as usize].zone = Zone::Nowhere;
            self.state_trigger_gone(id);
            // It triggered all the same: abilities that trigger on it triggering do (CR
            // 603.2, 603.3b).
            self.emit(Event::Custom {
                name: TRIGGERED_ABILITY_REMOVED.into(),
                player: Some(t.controller),
                obj: Some(id),
                amount: 0,
            });
            self.flush_events();
            return;
        }
        if let Some(saved) = t.saved {
            if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
                si.x = Some(saved.x);
            }
            self.saved_ctx.insert(id, saved);
        } else if let Some(x) = cycled_x.or(cast_self_x) {
            if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
                si.x = Some(x);
            }
        } else if let Some(ci) = etb_cast {
            // "The sacrificed creature" of an enters ability refers to the permanent its
            // spell's costs sacrificed (Adipose Offspring's emerge, CR 702.119a), as it last
            // existed on the battlefield (its ruling; CR 608.2h): the cost objects that were
            // sacrificed (this turn, as the spell was cast), by their last known
            // information — not those the costs tapped, returned or exiled.
            let sacrificed: Vec<Entity> = ci
                .cost_objects
                .iter()
                .filter(|o| self.history.sacrificed.iter().any(|(_, s)| s == *o))
                .map(|o| Entity::Object(*o))
                .collect();
            if !sacrificed.is_empty() {
                self.saved_ctx
                    .entry(id)
                    .or_default()
                    .vars
                    .insert(vars::SACRIFICED, sacrificed);
            }
            // CR 107.3m: the permanent's enters ability uses its spell's value of X.
            if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
                si.x = ci.x.or(chosen_x);
                si.cast = ci;
            }
        } else if let Some(x) = chosen_x {
            if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
                si.x = Some(x);
            }
        }
        self.emit(Event::AbilityTriggeredOnStack {
            ability: id,
            source: t.source,
        });
        self.flush_events();
    }

    pub(crate) fn resolve_trigger_immediately(&mut self, t: PendingTrigger) {
        let body = match (&t.body, &t.ability.kind) {
            (Some(b), _) => b.clone(),
            (None, AbilityKind::Triggered(tr)) => tr.body.clone(),
            _ => return,
        };
        // Delayed triggers resolve with the context saved when they were created.
        let mut ctx = t
            .saved
            .clone()
            .unwrap_or_else(|| Ctx::new(Some(t.source), t.controller));
        ctx.source = Some(t.source);
        ctx.controller = t.controller;
        ctx.event = Some(t.event.clone());
        // CR 605.4a: it resolves now; count it like a resolution from the stack.
        if let Some(o) = self.objects.get_mut(t.source.0 as usize) {
            *o.triggers_this_turn
                .entry(crate::ability_origin::counted_as(t.ability.uid) | turn_keys::RESOLVED)
                .or_insert(0) += 1;
        }
        let outer = self.perform(Some(crate::event_causes::Performing {
            obj: None,
            by: Some(t.controller),
            paying: false,
        }));
        self.exec(&body.effect, &mut ctx);
        self.perform(outer);
        crate::structure::record(&t.ability, &self.obj(t.source).chars.name, "resolved");
    }
}

/// What the state trigger `a` of `src` is kept under in `Game::state_triggers_active` while it
/// can't trigger again (CR 603.8): the same though its text is changed meanwhile.
pub(crate) fn state_trigger_key(src: ObjectId, a: &AbilityDef) -> (ObjectId, u64) {
    (src, crate::ability_origin::counted_as(a.uid))
}

/// The permanents immediately before the first of `events` (a batch and those after it in
/// the same flush), when any of them moved a permanent onto or off the battlefield: the
/// permanents now, less those that entered, plus those that left, under their old ids (as
/// they last existed, CR 603.10). Phasing from the batch of the first such move on is
/// undone too: a phased-out permanent is treated as though it doesn't exist (CR 702.26b),
/// and one phased out "until" a permanent leaves the battlefield phases in immediately
/// after that event (CR 610.4; `until::check_untils`, as these events are flushed), so a
/// permanent that phased in then (with what phased in along with it, attached to it, CR
/// 702.26g) wasn't there, and one that phased out then was. `None` when the battlefield is
/// the same. (Only which permanents there were: those that stayed are seen as they are
/// now.)
fn battlefield_before(g: &Game, events: &[Event]) -> Option<Arc<Vec<ObjectId>>> {
    let mut entered: BTreeSet<ObjectId> = BTreeSet::new();
    let mut left: Vec<ObjectId> = Vec::new();
    // Each permanent's first phasing (batch, phased in) and the batch of the first move.
    let mut phasing: Vec<(ObjectId, usize, bool)> = Vec::new();
    let mut first_move: Option<usize> = None;
    let mut batch = 0;
    for e in events {
        match e {
            Event::BatchBoundary => batch += 1,
            Event::ZoneChange {
                old, new, from, to, ..
            } => {
                if *to == Zone::Battlefield {
                    entered.insert(*new);
                }
                if *from == Zone::Battlefield && !entered.contains(old) && !left.contains(old) {
                    left.push(*old);
                }
                if *to == Zone::Battlefield || *from == Zone::Battlefield {
                    first_move.get_or_insert(batch);
                }
            }
            Event::PhasedIn { obj } | Event::PhasedOut { obj } => {
                if !phasing.iter().any(|(o, ..)| o == obj) {
                    phasing.push((*obj, batch, matches!(e, Event::PhasedIn { .. })));
                }
            }
            _ => {}
        }
    }
    let first_move = first_move?;
    // Phased out immediately before the first move (it and what's attached to it now,
    // which phased in with it), and phased in then.
    let mut absent: BTreeSet<ObjectId> = BTreeSet::new();
    let mut present: Vec<ObjectId> = Vec::new();
    for (o, b, phased_in) in phasing {
        if b < first_move {
            continue;
        }
        if phased_in {
            let mut todo = vec![o];
            while let Some(x) = todo.pop() {
                if absent.insert(x) {
                    todo.extend(g.attachments_of(Entity::Object(x)));
                }
            }
        } else {
            present.push(o);
        }
    }
    let mut out: Vec<ObjectId> = g
        .permanent_ids()
        .into_iter()
        .filter(|o| !entered.contains(o) && !absent.contains(o))
        .collect();
    for o in present {
        let ob = g.obj(o);
        if ob.zone == Zone::Battlefield
            && ob.phased_out
            && !entered.contains(&o)
            && !out.contains(&o)
            && !left.contains(&o)
        {
            out.push(o);
        }
    }
    out.extend(left);
    Some(Arc::new(out))
}

/// The objects of a "one or more" batch's matched events (`events`, a group) that their
/// trigger conditions saw in the zones they moved to (`EventInfo::seen_in_new_zone`), each
/// once: the batch judges each object as its own event was matched (CR 603.10, 801.7a).
pub(crate) fn seen_in_new_zones(events: &[EventInfo]) -> Vec<ObjectId> {
    let mut out: Vec<ObjectId> = Vec::new();
    for o in events.iter().flat_map(|i| i.seen_in_new_zone.iter()) {
        if !out.contains(o) {
            out.push(*o);
        }
    }
    out
}

/// The intervening "if" of a delayed triggered ability (CR 603.4, 603.7): its trigger
/// condition qualified by a condition (also under "this turn") that its body checks
/// again as it resolves (the whole body is "if [condition], [effect]"; see
/// `with_intervening_if` and `lose_control_trigger` in the compiler). Returns the trigger
/// condition without it, and the condition.
pub(crate) fn delayed_intervening(
    t: &TriggerCond,
    body: &Body,
) -> Option<(TriggerCond, Condition)> {
    match t {
        TriggerCond::Where { trigger, cond } => match &body.effect {
            Effect::If {
                cond: c, otherwise, ..
            } if matches!(**otherwise, Effect::Noop) && format!("{c:?}") == format!("{cond:?}") => {
                Some(((**trigger).clone(), cond.clone()))
            }
            _ => None,
        },
        TriggerCond::ThisTurn(inner) => {
            delayed_intervening(inner, body).map(|(t, c)| (TriggerCond::ThisTurn(Box::new(t)), c))
        }
        _ => None,
    }
}

/// How the permanents looked immediately before the first of `events` (a batch): the
/// appearance taken by the batch's first zone change that took one (CR 603.10), less the
/// permanents that left the battlefield in the batch (they keep their last known
/// information, with how they left).
fn appearance_before(events: &[Event]) -> Option<Arc<Vec<crate::object::GameObject>>> {
    let batch = || {
        events
            .iter()
            .take_while(|e| !matches!(e, Event::BatchBoundary))
    };
    let app = batch().find_map(|e| match e {
        Event::ZoneChange {
            lookback: Some(lb), ..
        } => lb.appearance.clone(),
        _ => None,
    })?;
    let left: Vec<ObjectId> = batch()
        .filter_map(|e| match e {
            Event::ZoneChange {
                old,
                from: Zone::Battlefield,
                ..
            } => Some(*old),
            _ => None,
        })
        .collect();
    if !app.iter().any(|o| left.contains(&o.id)) {
        return Some(app);
    }
    Some(Arc::new(
        app.iter()
            .filter(|o| !left.contains(&o.id))
            .cloned()
            .collect(),
    ))
}

/// "The first time [A] or [one or more B] ... each turn" (`FirstTimeEachTurn(AnyOf(..))`
/// with a "one or more" alternative): the first time either happens is one trigger event
/// (it can't be split into "the first A" and "the first B", which could each trigger it
/// once a turn). It's detected per batch of simultaneous events, as one batched condition
/// over the alternatives with their "one or more" removed, grouped as the batched
/// alternative groups its events (CR 603.2c): the returned condition, still marked "for
/// the first time each turn", and that grouping. `None` for any other condition, or when
/// a batched alternative has a condition on its whole batch.
fn first_time_over_batched(c: &TriggerCond) -> Option<(Box<TriggerCond>, BatchPer)> {
    let TriggerCond::FirstTimeEachTurn(inner) = c else {
        return None;
    };
    let TriggerCond::AnyOf(v) = &**inner else {
        return None;
    };
    let mut per: Option<BatchPer> = None;
    let mut alts: Vec<TriggerCond> = Vec::new();
    for a in v {
        match a {
            TriggerCond::Batched { trigger, per: p } => {
                if per.is_some_and(|q| q != *p) {
                    return None;
                }
                per = Some(*p);
                alts.push((**trigger).clone());
            }
            TriggerCond::Where { trigger, .. }
                if matches!(**trigger, TriggerCond::Batched { .. }) =>
            {
                return None;
            }
            other => alts.push(other.clone()),
        }
    }
    let per = per?;
    Some((
        Box::new(TriggerCond::FirstTimeEachTurn(Box::new(
            TriggerCond::AnyOf(alts),
        ))),
        per,
    ))
}

/// The events of the batch of simultaneous events that `events` starts with (up to the
/// next [`Event::BatchBoundary`]).
fn batch_of(events: &[Event]) -> std::collections::VecDeque<Event> {
    events
        .iter()
        .take_while(|e| !matches!(e, Event::BatchBoundary))
        .cloned()
        .collect()
}

/// For the events of one batch (up to the next [`Event::BatchBoundary`]), the controller
/// each permanent whose control changes in it had before (CR 603.10d).
fn control_before_fn(events: &[Event]) -> BTreeMap<ObjectId, PlayerId> {
    let mut out = BTreeMap::new();
    for e in events
        .iter()
        .take_while(|e| !matches!(e, Event::BatchBoundary))
    {
        if let Event::ControlChanged { obj, from, .. } = e {
            out.entry(*obj).or_insert(*from);
        }
    }
    out
}

impl Game {
    /// Records in each of the event infos of a triggered ability with trigger condition
    /// `trigger` the kind of event that made it trigger (`EventInfo::triggered_by`, what
    /// "[a permanent entering] causes a triggered ability to trigger" looks at, CR 603.2).
    /// A card put onto the battlefield from another zone both leaves that zone and enters
    /// the battlefield, two separate things: the ability was triggered by a permanent
    /// entering only if the trigger event that matched is the entering (the zone change's
    /// destination side, whatever the wording: "enters or attacks", "enters, if ...",
    /// "enters from a graveyard"), not the card leaving the zone it came from ("Whenever one
    /// or more creature cards leave your graveyard", the origin side). Interpretation
    /// `ability-triggered-cause-is-the-event`.
    fn tag_triggering_event(
        &self,
        trigger: &TriggerCond,
        base: &Ctx,
        mut infos: Vec<EventInfo>,
        ev: &Event,
    ) -> Vec<EventInfo> {
        use crate::events::TriggeringEvent;
        let Some(k) = TriggeringEvent::of(ev) else {
            return infos;
        };
        if infos.is_empty()
            || (k == TriggeringEvent::Entered && self.matched_zone_left(trigger, base, ev))
        {
            return infos;
        }
        for i in &mut infos {
            i.triggered_by = Some(k);
        }
        infos
    }

    /// Whether `ev` is a card put onto the battlefield from another zone and the trigger
    /// event of `t` that matched it is the card leaving the zone it came from, not the
    /// permanent entering (decided by the user, Nov 12): the statics by which a permanent
    /// entering doesn't cause abilities to trigger (Torpor Orb, `kw::torpor`) or causes them
    /// to trigger an additional time (Panharmonicon, [`Game::additional_triggers`]) don't
    /// apply to it. Interpretation `ability-triggered-cause-is-the-event`.
    pub(crate) fn matched_leaving_as_it_entered(
        &self,
        t: &TriggerCond,
        base: &Ctx,
        ev: &Event,
    ) -> bool {
        matches!(
            ev,
            Event::ZoneChange {
                to: Zone::Battlefield,
                ..
            }
        ) && self.matched_zone_left(t, base, ev)
    }

    /// Whether the trigger event of `t` that matched zone change `ev` is the object leaving
    /// the zone it came from ("leaves your graveyard", "leaves your hand": an origin and no
    /// destination) rather than its arrival in the new zone. With several trigger
    /// conditions (`TriggerCond::AnyOf`), only if every one that matched it is about the
    /// leaving: one that matched the entering makes the permanent entering a cause of the
    /// ability triggering, whichever comes first in its text.
    fn matched_zone_left(&self, t: &TriggerCond, base: &Ctx, ev: &Event) -> bool {
        self.matched_only(t, base, ev, leaves_a_zone)
    }

    /// Whether every trigger condition of `t` that matched `ev` is of the kind `is`.
    fn matched_only(
        &self,
        t: &TriggerCond,
        base: &Ctx,
        ev: &Event,
        is: fn(&TriggerCond) -> bool,
    ) -> bool {
        match t {
            // (Most abilities name none of the kind: their conditions aren't matched again.)
            TriggerCond::AnyOf(v) if !v.iter().any(|c| names(c, is)) => false,
            TriggerCond::AnyOf(v) => {
                let mut matched = v
                    .iter()
                    .filter(|c| !self.trigger_matches_ctx(c, base, ev).is_empty())
                    .peekable();
                matched.peek().is_some() && matched.all(|c| self.matched_only(c, base, ev, is))
            }
            TriggerCond::Where { trigger: c, .. }
            | TriggerCond::Batched { trigger: c, .. }
            | TriggerCond::FirstTimeEachTurn(c)
            | TriggerCond::ThisTurn(c)
            | TriggerCond::UntilYourNextTurn(c)
            | TriggerCond::ThisCombat(c)
            | TriggerCond::ForAsLongAs(c, _)
            | TriggerCond::Noncombat(c) => self.matched_only(c, base, ev, is),
            c => is(c),
        }
    }
}

/// About an object leaving a zone: an origin and no destination.
fn leaves_a_zone(t: &TriggerCond) -> bool {
    matches!(
        t,
        TriggerCond::ZoneChange {
            from: Some(_),
            to: None,
            ..
        }
    )
}

/// About an object being put into a zone "from anywhere": a destination and no origin.
fn puts_from_anywhere(t: &TriggerCond) -> bool {
    matches!(
        t,
        TriggerCond::ZoneChange {
            from: None,
            to: Some(_),
            ..
        }
    )
}

/// Whether some trigger condition of `t` is of the kind `is`, one that
/// [`Game::matched_only`] can find to have matched.
fn names(t: &TriggerCond, is: fn(&TriggerCond) -> bool) -> bool {
    match t {
        TriggerCond::AnyOf(v) => v.iter().any(|c| names(c, is)),
        TriggerCond::Where { trigger: c, .. }
        | TriggerCond::Batched { trigger: c, .. }
        | TriggerCond::FirstTimeEachTurn(c)
        | TriggerCond::ThisTurn(c)
        | TriggerCond::UntilYourNextTurn(c)
        | TriggerCond::ThisCombat(c)
        | TriggerCond::ForAsLongAs(c, _)
        | TriggerCond::Noncombat(c) => names(c, is),
        c => is(c),
    }
}

/// Whether a trigger condition is about sacrificing ("whenever you sacrifice a creature"),
/// the event that causes a creature to die rather than its dying (CR 603.2d).
pub(crate) fn on_sacrifice(t: &TriggerCond) -> bool {
    match t {
        TriggerCond::Sacrificed(_) | TriggerCond::YouSacrifice(_) => true,
        TriggerCond::Where { trigger, .. }
        | TriggerCond::FirstTimeEachTurn(trigger)
        | TriggerCond::Batched { trigger, .. }
        | TriggerCond::ThisTurn(trigger)
        | TriggerCond::UntilYourNextTurn(trigger)
        | TriggerCond::ThisCombat(trigger)
        | TriggerCond::ForAsLongAs(trigger, _)
        | TriggerCond::Noncombat(trigger) => on_sacrifice(trigger),
        TriggerCond::AnyOf(ts) => ts.iter().all(on_sacrifice),
        _ => false,
    }
}
