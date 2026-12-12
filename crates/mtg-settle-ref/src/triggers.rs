//! Triggered abilities: detecting the model's triggered abilities from events (CR 603.2,
//! 603.6, 603.10), state triggers (CR 603.8), abilities that trigger on another ability
//! triggering, and putting waiting abilities on the stack in APNAP order (CR 603.3b, 101.4,
//! 800.4d).

use crate::model::*;
use crate::policy::{ask, Answer, Decision, DecisionRecord, Policy};
use crate::query::*;
use crate::sba::final_chapter;

/// What caused an ability to trigger, for additional-trigger effects (CR 603.2d): the
/// objects whose leaving the battlefield (with where they went; `None`: out of the game
/// with their owner) is the trigger event, as they last existed. Empty for other events,
/// and for "whenever a player sacrifices" abilities, whose trigger event is the sacrifice,
/// not the dying (Teysa Karlov, Drivnod rulings; reading 30).
pub type Causes<'a> = [(&'a Object, Option<Zone>)];

/// How many times an ability of `src` triggers (CR 603.2d): once, plus once for each
/// functioning additional-trigger static ability in `state` (the look-back state for
/// abilities that look back, so a Teysa or Gandalf leaving at the same time counts) that
/// applies to it.
pub fn trigger_times(state: &State, src: &Object, causes: &Causes) -> usize {
    1 + active_statics(state)
        .iter()
        .filter(|(st, s)| match &s.effect {
            StaticEffect::DyingTriggersAdditionalTime => {
                on_battlefield(src)
                    && src.controller == st.controller
                    && causes.iter().any(|(o, to)| {
                        *to == Some(Zone::Graveyard) && has_type(o, CardType::Creature)
                    })
            }
            StaticEffect::AdditionalTrigger {
                cause,
                abilities_of,
                as_long_as,
            } => {
                *as_long_as
                    && abilities_of_match(state, st, src, abilities_of)
                    && cause_matches(state, st, cause, causes)
            }
            _ => false,
        })
        .count()
}

fn abilities_of_match(state: &State, st: &Object, src: &Object, whose: &AbilitiesOf) -> bool {
    match whose {
        AbilitiesOf::Permanents { filter } => {
            on_battlefield(src)
                && src.controller == st.controller
                && filter_matches(state, filter, src, st.controller, st.id)
        }
        AbilitiesOf::Attached => {
            on_battlefield(src) && st.attached_to == Some(Attachment::Object(src.id))
        }
        AbilitiesOf::ThisOrYourEmblems => {
            (src.id == st.id && on_battlefield(src))
                || (src.zone == Zone::Command
                    && has_type(src, CardType::Emblem)
                    && src.owner == st.controller)
        }
    }
}

fn cause_matches(state: &State, st: &Object, cause: &TriggerCause, causes: &Causes) -> bool {
    match cause {
        TriggerCause::Any => true,
        TriggerCause::Dying { filter } => causes.iter().any(|(o, to)| {
            *to == Some(Zone::Graveyard) && filter_matches(state, filter, o, st.controller, st.id)
        }),
        TriggerCause::EnteringOrLeaving { filter } => causes
            .iter()
            .any(|(o, _)| filter_matches(state, filter, o, st.controller, st.id)),
        TriggerCause::Inert { .. } => false,
    }
}

/// Push `t` as many times as the ability triggers.
fn push_times(out: &mut Vec<PendingTrigger>, t: PendingTrigger, times: usize) {
    for _ in 0..times {
        out.push(t.clone());
    }
}

/// The triggered ability functions where its source is: with no `zones`, while the source
/// is a phased-in permanent or (emblems, schemes, planes, phenomena) in the command zone
/// (CR 113.6, 113.6p); otherwise only in the zones listed (113.6b, 113.6m: Bridge from
/// Below's "if this card is in your graveyard", Furious Forebear's "while this card is in
/// your graveyard"), the battlefield meaning a phased-in permanent.
pub fn ability_functions(src: &Object, ab: &TriggeredAbility) -> bool {
    if ab.zones.is_empty() {
        return functioning(src);
    }
    ab.zones.iter().any(|z| match z {
        Zone::Battlefield => on_battlefield(src),
        z => src.zone == *z,
    })
}

/// Plane and phenomenon cards are exempt from the limited range of influence option, except
/// in Grand Melee (CR 801.18).
fn range_exempt(state: &State, src: &Object) -> bool {
    !state.variant.grand_melee
        && src.zone == Zone::Command
        && (has_type(src, CardType::Plane) || has_type(src, CardType::Phenomenon))
}

/// Object `o` (as it was involved in the trigger event) is within the range of influence of
/// the controller of `src` (CR 801.7, 801.7a: the event must happen entirely within it).
fn sees(state: &State, src: &Object, o: &Object) -> bool {
    range_exempt(state, src) || object_in_range(state, controller_of(src), o)
}

fn sees_player(state: &State, src: &Object, p: PlayerId) -> bool {
    range_exempt(state, src) || player_in_range(state, controller_of(src), p)
}

/// The ability can trigger now: its intervening "if" holds (603.4, as given), it hasn't
/// already triggered this turn if it triggers only once each turn, and, for "during your
/// turn", its controller is the active player.
pub fn can_trigger(state: &State, src: &Object, ab: &TriggeredAbility) -> bool {
    ability_functions(src, ab)
        && ab.intervening_if
        && !(ab.once_each_turn && ab.triggered_this_turn)
        && (!ab.during_your_turn || controller_of(src) == state.active_player)
}

fn pending(src: &Object, ab: &TriggeredAbility) -> PendingTrigger {
    PendingTrigger {
        source: src.id,
        controller: controller_of(src),
        label: ab.label.clone(),
        kind: AbilityKind::Other,
        on_ability_triggering: false,
        state_trigger: false,
        from_scheme: has_type(src, CardType::Scheme),
        about_object: None,
        about_player: None,
    }
}

/// The triggered abilities that `events` trigger. Leaves-the-battlefield, loses-the-game and
/// becomes-unattached abilities look back in time (CR 603.10a, 603.10c, 603.10f): their
/// sources, controllers and the objects involved are taken from `lookback`. Chapter
/// abilities use `current`. Abilities that trigger on these triggering (CR 603.3b) follow
/// the abilities they trigger on.
pub fn detect(lookback: &State, current: &State, events: &[Event]) -> Vec<PendingTrigger> {
    let mut out = Vec::new();
    // Objects whose unattachment is its own event (704.5p for an Aura that is also a
    // creature, then 704.5m): they don't become unattached a second time by leaving.
    let unattached: Vec<ObjId> = events
        .iter()
        .filter_map(|e| match e {
            Event::Unattached { object, .. } => Some(*object),
            _ => None,
        })
        .collect();
    let leaving_unattaches =
        |object: ObjId, lki: &Object, to: Option<Zone>, out: &mut Vec<PendingTrigger>| {
            if !unattached.contains(&object) {
                left_attached(lookback, object, lki, to, out);
            }
        };
    for e in events {
        match e {
            Event::ZoneChange {
                object,
                from: Zone::Battlefield,
                to,
                lki,
                sacrificed,
                ..
            } => {
                left_battlefield(lookback, *object, lki, Some(*to), *sacrificed, &mut out);
                leaving_unattaches(*object, lki, Some(*to), &mut out);
            }
            Event::LeftGameWithOwner { object, lki } if on_battlefield(lki) => {
                left_battlefield(lookback, *object, lki, None, false, &mut out);
                leaving_unattaches(*object, lki, None, &mut out);
            }
            Event::PlayerLost { player, .. } => {
                for src in lookback.objects.iter() {
                    for ab in src
                        .triggers
                        .iter()
                        .filter(|a| can_trigger(lookback, src, a))
                    {
                        if let TriggerEvent::PlayerLosesGame { player: rel } = ab.event {
                            if rel_matches(lookback, rel, controller_of(src), *player)
                                && sees_player(lookback, src, *player)
                            {
                                let mut t = pending(src, ab);
                                t.about_player = Some(*player);
                                push_times(&mut out, t, trigger_times(lookback, src, &[]));
                            }
                        }
                    }
                }
            }
            Event::Unattached {
                object,
                from: Attachment::Object(from),
                ..
            } => {
                if let Some(src) = obj(lookback, *object).filter(|o| functioning(o)) {
                    for ab in src
                        .triggers
                        .iter()
                        .filter(|a| can_trigger(lookback, src, a))
                    {
                        let from_seen = obj(lookback, *from)
                            .map(|o| sees(lookback, src, o))
                            .unwrap_or(true);
                        if matches!(ab.event, TriggerEvent::BecomesUnattached) && from_seen {
                            let mut t = pending(src, ab);
                            t.about_object = Some(*from);
                            push_times(&mut out, t, trigger_times(lookback, src, &[]));
                        }
                    }
                }
            }
            Event::LoreCountersAdded {
                object,
                before,
                after,
            } => {
                if let Some(src) = obj(current, *object).filter(|o| functioning(o)) {
                    let fin = final_chapter(src);
                    for ab in src.triggers.iter().filter(|a| can_trigger(current, src, a)) {
                        if let TriggerEvent::Chapter { chapter } = ab.event {
                            if *before < chapter && chapter <= *after {
                                let mut t = pending(src, ab);
                                t.kind = AbilityKind::Chapter {
                                    chapter,
                                    final_chapter: Some(chapter) == fin,
                                };
                                push_times(&mut out, t, trigger_times(current, src, &[]));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    one_or_more(lookback, events, &mut out);
    let meta = on_triggering(current, &out);
    out.extend(meta);
    out
}

/// The objects that left the battlefield in `events` (one event), with their last known
/// information and where they went (`None`: out of the game with their owner).
fn left_objects(events: &[Event]) -> Vec<(ObjId, &Object, Option<Zone>)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::ZoneChange {
                object,
                from: Zone::Battlefield,
                to,
                lki,
                ..
            } => Some((*object, &**lki, Some(*to))),
            Event::LeftGameWithOwner { object, lki } if on_battlefield(lki) => {
                Some((*object, &**lki, None))
            }
            _ => None,
        })
        .collect()
}

/// "Whenever one or more [filter] die / leave the battlefield": once per event (`events`
/// are one event) in which at least one matching object did so (CR 603.2c). A creature
/// dying among them makes abilities of permanents trigger additional times (603.2d).
fn one_or_more(lookback: &State, events: &[Event], out: &mut Vec<PendingTrigger>) {
    let left = left_objects(events);
    if left.is_empty() {
        return;
    }
    for src in lookback.objects.iter() {
        for ab in src
            .triggers
            .iter()
            .filter(|a| can_trigger(lookback, src, a))
        {
            let TriggerEvent::OneOrMore { what, filter } = &ab.event else {
                continue;
            };
            let matching: Vec<&(ObjId, &Object, Option<Zone>)> = left
                .iter()
                .filter(|(_, lki, to)| {
                    let dies = *to == Some(Zone::Graveyard);
                    let how = match what {
                        LeaveKind::Dies | LeaveKind::PutIntoGraveyard => dies,
                        LeaveKind::LeavesBattlefield => true,
                        LeaveKind::LeavesWithoutDying => !dies,
                    };
                    how && sees(lookback, src, lki)
                        && filter_matches(lookback, filter, lki, controller_of(src), src.id)
                })
                .collect();
            let Some((first, _, _)) = matching.first() else {
                continue;
            };
            let causes: Vec<(&Object, Option<Zone>)> =
                matching.iter().map(|(_, lki, to)| (*lki, *to)).collect();
            let mut t = pending(src, ab);
            t.about_object = Some(*first);
            push_times(out, t, trigger_times(lookback, src, &causes));
        }
    }
}

/// Apply "this ability triggers only once each turn" to abilities that just triggered
/// (`triggered`, detected against `lookback`): drop instances of an ability that already
/// triggered this turn (as recorded in `lookback` or `current`) or earlier in the list, and
/// record the triggering on the source in `current` if it is still the same object.
pub fn once_each_turn(
    lookback: &State,
    current: &mut State,
    triggered: Vec<PendingTrigger>,
) -> Vec<PendingTrigger> {
    let mut seen: Vec<(ObjId, String)> = Vec::new();
    let mut out = Vec::new();
    for t in triggered {
        let ability = |s: &State| {
            obj(s, t.source).and_then(|o| {
                o.triggers
                    .iter()
                    .find(|a| a.label == t.label && a.once_each_turn)
                    .cloned()
            })
        };
        let Some(ab) = ability(lookback).or_else(|| ability(current)) else {
            out.push(t);
            continue;
        };
        let key = (t.source, t.label.clone());
        let already = ab.triggered_this_turn
            || ability(current)
                .map(|a| a.triggered_this_turn)
                .unwrap_or(false)
            || seen.contains(&key);
        if already {
            continue;
        }
        seen.push(key);
        if let Some(o) = obj_mut(current, t.source) {
            for a in o
                .triggers
                .iter_mut()
                .filter(|a| a.label == t.label && a.once_each_turn)
            {
                a.triggered_this_turn = true;
            }
        }
        out.push(t);
    }
    out
}

fn left_battlefield(
    lookback: &State,
    object: ObjId,
    lki: &Object,
    to: Option<Zone>,
    sacrificed: bool,
    out: &mut Vec<PendingTrigger>,
) {
    // CR 700.4: "dies" means "is put into a graveyard from the battlefield", whatever the
    // permanent is (a Rat Aura dies: "Whenever a Rat dies").
    let dies = to == Some(Zone::Graveyard);
    for src in lookback.objects.iter() {
        for ab in src
            .triggers
            .iter()
            .filter(|a| can_trigger(lookback, src, a))
        {
            let matched = match &ab.event {
                TriggerEvent::Dies { filter } => {
                    dies && filter_matches(lookback, filter, lki, controller_of(src), src.id)
                }
                TriggerEvent::PutIntoGraveyardFromBattlefield { filter } => {
                    to == Some(Zone::Graveyard)
                        && filter_matches(lookback, filter, lki, controller_of(src), src.id)
                }
                TriggerEvent::LeavesBattlefield { filter } => {
                    filter_matches(lookback, filter, lki, controller_of(src), src.id)
                }
                TriggerEvent::LeavesWithoutDying { filter } => {
                    !dies && filter_matches(lookback, filter, lki, controller_of(src), src.id)
                }
                TriggerEvent::Sacrificed { filter } => {
                    sacrificed && filter_matches(lookback, filter, lki, controller_of(src), src.id)
                }
                _ => false,
            };
            // 801.7, 801.7a: the leaving permanent, as it last existed, must be within the
            // range of influence of the ability's controller.
            if !matched || !sees(lookback, src, lki) {
                continue;
            }
            // The permanent leaving is the trigger event of dies, put-into-a-graveyard and
            // leaves-the-battlefield abilities; a sacrifice ability triggers on the
            // sacrifice, not the dying (Teysa Karlov rulings). Only abilities of permanents
            // trigger additional times for "a triggered ability of a permanent you control",
            // not those of emblems or other command-zone objects.
            let sacrifice = matches!(ab.event, TriggerEvent::Sacrificed { .. });
            let causes: &Causes = if sacrifice { &[] } else { &[(lki, to)] };
            let mut t = pending(src, ab);
            t.about_object = Some(object);
            push_times(out, t, trigger_times(lookback, src, causes));
        }
    }
}

/// A permanent that leaves the battlefield while attached to a permanent becomes unattached
/// from it (Grafted Wargear ruling: "if Grafted Wargear leaves the battlefield"); its own
/// "becomes unattached" abilities look back in time (CR 603.10c).
fn left_attached(
    lookback: &State,
    object: ObjId,
    lki: &Object,
    to: Option<Zone>,
    out: &mut Vec<PendingTrigger>,
) {
    let Some(Attachment::Object(from)) = lki.attached_to else {
        return;
    };
    let Some(src) = obj(lookback, object).filter(|o| functioning(o)) else {
        return;
    };
    if let Some(f) = obj(lookback, from) {
        if !sees(lookback, src, f) {
            return;
        }
    }
    for ab in src
        .triggers
        .iter()
        .filter(|a| can_trigger(lookback, src, a))
    {
        if matches!(ab.event, TriggerEvent::BecomesUnattached) {
            let mut t = pending(src, ab);
            t.about_object = Some(from);
            push_times(out, t, trigger_times(lookback, src, &[(lki, to)]));
        }
    }
}

/// Abilities whose trigger condition is another ability triggering (CR 603.3b): currently
/// "whenever the final chapter ability of a Saga [rel controls] triggers".
pub fn on_triggering(current: &State, triggered: &[PendingTrigger]) -> Vec<PendingTrigger> {
    let mut out = Vec::new();
    for t in triggered {
        let AbilityKind::Chapter {
            final_chapter: true,
            ..
        } = t.kind
        else {
            continue;
        };
        for src in current.objects.iter() {
            for ab in src.triggers.iter().filter(|a| can_trigger(current, src, a)) {
                if let TriggerEvent::FinalChapterTriggers { controller } = ab.event {
                    if rel_matches(current, controller, controller_of(src), t.controller)
                        && sees_player(current, src, t.controller)
                    {
                        let mut m = pending(src, ab);
                        m.on_ability_triggering = true;
                        m.about_object = Some(t.source);
                        push_times(&mut out, m, trigger_times(current, src, &[]));
                    }
                }
            }
        }
    }
    out
}

/// State triggers (CR 603.8) whose condition holds and that aren't already waiting or on
/// the stack.
pub fn detect_state(state: &State) -> Vec<PendingTrigger> {
    let mut out = Vec::new();
    for src in state.objects.iter() {
        for ab in src.triggers.iter().filter(|a| can_trigger(state, src, a)) {
            let TriggerEvent::State { condition } = &ab.event else {
                continue;
            };
            let holds = state_condition_holds(state, condition, src);
            if !holds {
                continue;
            }
            let already = state
                .pending_triggers
                .iter()
                .any(|t| t.state_trigger && t.source == src.id && t.label == ab.label)
                || state.stack.iter().any(|s| {
                    s.kind == StackKind::TriggeredAbility
                        && s.state_trigger
                        && s.source == src.id
                        && s.label == ab.label
                });
            if !already {
                let mut t = pending(src, ab);
                t.state_trigger = true;
                push_times(&mut out, t, trigger_times(state, src, &[]));
            }
        }
    }
    out
}

/// Does a state-trigger condition hold for an ability of `src` (CR 603.8)?
pub fn state_condition_holds(state: &State, condition: &StateCondition, src: &Object) -> bool {
    let you = controller_of(src);
    let count = |filter: &Filter, controller: Option<PlayerId>| {
        state
            .objects
            .iter()
            .filter(|o| {
                on_battlefield(o)
                    && controller.map(|c| o.controller == c).unwrap_or(true)
                    && sees(state, src, o)
                    && filter_matches(state, filter, o, you, src.id)
            })
            .count() as i64
    };
    let hand = |p: PlayerId| {
        state
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Hand && o.owner == p)
            .count() as i64
    };
    match condition {
        StateCondition::YouControlNo { filter } => count(filter, Some(you)) == 0,
        StateCondition::NoCardsInHand => hand(you) == 0,
        StateCondition::LifeAtMost { life } => {
            life_of(state, you).map(|l| l <= *life).unwrap_or(false)
        }
        StateCondition::Player {
            players,
            all,
            predicate,
        } => {
            let ok = |p: PlayerId| match predicate {
                PlayerPredicate::Life { at_least, at_most } => life_of(state, p)
                    .map(|l| {
                        Range {
                            at_least: *at_least,
                            at_most: *at_most,
                        }
                        .contains(l)
                    })
                    .unwrap_or(false),
                PlayerPredicate::CardsInHand { at_least, at_most } => Range {
                    at_least: *at_least,
                    at_most: *at_most,
                }
                .contains(hand(p)),
                PlayerPredicate::Controls {
                    filter,
                    at_least,
                    at_most,
                } => Range {
                    at_least: *at_least,
                    at_most: *at_most,
                }
                .count_contains(count(filter, Some(p))),
            };
            let mut who = state
                .players
                .iter()
                .filter(|p| {
                    !p.left_game
                        && rel_matches(state, *players, you, p.id)
                        && sees_player(state, src, p.id)
                })
                .map(|p| p.id);
            if *all {
                who.all(ok)
            } else {
                who.any(ok)
            }
        }
        StateCondition::Battlefield {
            filter,
            at_least,
            at_most,
        } => Range {
            at_least: *at_least,
            at_most: *at_most,
        }
        .count_contains(count(filter, None)),
        StateCondition::This { filter } => filter_matches(state, filter, src, you, src.id),
    }
}

/// One step of putting triggered abilities on the stack, for the log.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Placement {
    /// The player (with shared team turns, the first player in APNAP order of the team) who
    /// put these on the stack.
    pub player: PlayerId,
    pub part: u8,
    /// In the order put on the stack (the last one is on top).
    pub triggers: Vec<PendingTrigger>,
}

/// Put every waiting triggered ability on the stack (CR 603.3b): first, each player in APNAP
/// order puts the ones they control whose trigger condition isn't another ability
/// triggering, in any order they choose; second, the same for the rest. With shared team
/// turns each team does this for all its players' abilities at once, the active team first
/// (CR 805.7); the decision is asked of the team's first player in APNAP order. Abilities
/// controlled by players who left the game aren't put on the stack (CR 800.4d).
pub fn put_on_stack(
    state: &mut State,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) -> (Vec<Placement>, Vec<Performed>) {
    let waiting = std::mem::take(&mut state.pending_triggers);
    let mut placements = Vec::new();
    let mut dropped = Vec::new();
    let order = apnap_order(state);
    let units: Vec<Vec<PlayerId>> = if shared_team_turns(state) {
        team_units(state, &order)
    } else {
        order.iter().map(|p| vec![*p]).collect()
    };
    for t in waiting.iter().filter(|t| !in_game(state, t.controller)) {
        dropped.push(Performed {
            rule: "800.4d".into(),
            event: Event::TriggerNotPut { trigger: t.clone() },
        });
    }
    for part in [1u8, 2] {
        for unit in &units {
            let p = unit[0];
            let mine: Vec<PendingTrigger> = waiting
                .iter()
                .filter(|t| unit.contains(&t.controller) && t.on_ability_triggering == (part == 2))
                .cloned()
                .collect();
            if mine.is_empty() {
                continue;
            }
            let ordered: Vec<PendingTrigger> = if mine.len() == 1 {
                mine
            } else {
                match ask(
                    policy,
                    decisions,
                    Decision::TriggerOrder {
                        player: p,
                        part,
                        triggers: mine.clone(),
                    },
                ) {
                    Answer::Order { order } => order.iter().map(|i| mine[*i].clone()).collect(),
                    _ => mine,
                }
            };
            for t in &ordered {
                state.stack.push(StackItem {
                    kind: StackKind::TriggeredAbility,
                    source: t.source,
                    controller: t.controller,
                    label: t.label.clone(),
                    ability_kind: t.kind,
                    state_trigger: t.state_trigger,
                    from_scheme: t.from_scheme,
                });
            }
            placements.push(Placement {
                player: p,
                part,
                triggers: ordered,
            });
        }
    }
    (placements, dropped)
}
