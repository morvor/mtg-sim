//! The limited range of influence option (CR 801).
//!
//! A player's range of influence is the maximum distance from that player, in seats,
//! that they can affect (CR 801.2). Seats of players who have left the game don't count,
//! but which players are within each player's range is determined only as each turn
//! begins (CR 801.2c, 807.4h). The engine applies the option at these points:
//!
//! * attacking only players within range ([`super::attack`], CR 801.3);
//! * targets ([`crate::stack`], CR 801.4) and other choices of objects and players
//!   ([`opponents_to_choose`], CR 801.5);
//! * activating abilities (CR 801.6) and triggering (CR 801.7, [`trigger_in_range`]);
//! * Auras, Equipment and Fortifications ([`attachment_in_range`], CR 801.8, 801.9);
//! * what spells and abilities affect and see: groups of players and objects, static
//!   abilities ([`sees_player`], [`sees_object`], CR 801.10, 801.11);
//! * the world rule (CR 801.12) and replacement and prevention effects (CR 801.13);
//! * winning, draws and loops (CR 801.14–801.16, in [`crate::game_end`]).

use crate::game::{Game, PendingTrigger, Variant};
use crate::object::{EventInfo, ObjKind, Zone};
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Players within each player's range of influence, determined as the turn began
/// (CR 801.2c).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RangeState {
    /// For each player with a limited range, the players within it (including
    /// themselves). Empty until a turn has begun, in which case ranges are measured from
    /// the current seating.
    pub within: BTreeMap<PlayerId, Vec<PlayerId>>,
}

/// Whether any player's range of influence is limited in this game (a cheap check).
pub fn option_used(g: &Game) -> bool {
    g.config.range_of_influence.is_some()
        || !g.config.player_ranges.is_empty()
        || matches!(g.config.variant, Variant::Emperor | Variant::GrandMelee)
}

/// A player's range of influence (CR 801.2), `None` if unlimited: their own range if the
/// game gives players different ranges (CR 801.2a), else the game's. In the Emperor
/// variant it's 2 for emperors and 1 for generals unless the game says otherwise
/// (CR 809.3a); in Grand Melee it's 1 (CR 807.2a).
pub fn range_of(g: &Game, p: PlayerId) -> Option<u32> {
    if let Some((_, n)) = g.config.player_ranges.iter().find(|(q, _)| *q == p) {
        return Some(*n);
    }
    if let Some(n) = g.config.range_of_influence {
        return Some(n);
    }
    match g.config.variant {
        Variant::Emperor => {
            let teams: Vec<u8> = g.players.iter().map(|q| q.team).collect();
            Some(super::setup::emperor_variant_range(&teams, p.idx()))
        }
        Variant::GrandMelee => Some(1),
        _ => None,
    }
}

/// Seats between `a` and `b` in the shorter direction around the table, counting only the
/// seats of players in `seated`.
pub fn seat_distance(seated: &[PlayerId], a: PlayerId, b: PlayerId) -> Option<u32> {
    let i = seated.iter().position(|p| *p == a)?;
    let j = seated.iter().position(|p| *p == b)?;
    let n = seated.len();
    let d = (i + n - j) % n;
    Some(d.min(n - d) as u32)
}

/// The players within `p`'s range of influence right now, measured over the players still
/// in the game (CR 801.2, 801.2b).
fn measure(g: &Game, p: PlayerId) -> Option<Vec<PlayerId>> {
    let n = range_of(g, p)?;
    let seated = g.players_in_game();
    let mut out: Vec<PlayerId> = seated
        .iter()
        .copied()
        .filter(|q| seat_distance(&seated, p, *q).is_some_and(|d| d <= n))
        .collect();
    if !out.contains(&p) {
        out.push(p);
    }
    Some(out)
}

/// CR 801.2c: the particular players within each player's range of influence are
/// determined as each turn begins.
pub fn determine(g: &mut Game) {
    if !option_used(g) {
        g.multiplayer.range.within.clear();
        return;
    }
    let mut within = BTreeMap::new();
    for p in g.player_ids() {
        // One who left the game has no seat to measure from: what they could affect last is
        // what the effects they left behind still do (CR 800.4i, 800.4m; register
        // `range-of-a-player-who-left`).
        // (If no turn had begun yet, `was_in_range` goes by their old seat.)
        if !g.player(p).in_game() {
            if let Some(v) = g.multiplayer.range.within.get(&p) {
                within.insert(p, v.clone());
            }
            continue;
        }
        if let Some(v) = measure(g, p) {
            within.insert(p, v);
        }
    }
    g.multiplayer.range.within = within;
}

/// Whether player `b` is within player `a`'s range of influence (CR 801.2). A player is
/// always within their own range (CR 801.2b); a player who has left the game is within
/// no one's.
pub fn player_in_range(g: &Game, a: PlayerId, b: PlayerId) -> bool {
    if a != b && option_used(g) && !g.player(b).in_game() {
        return false;
    }
    was_in_range(g, a, b)
}

/// Whether player `b` is within player `a`'s range of influence as determined when the
/// turn began (CR 801.2c), even if `b` has since left the game — for events that include
/// a player leaving (CR 801.7a).
fn was_in_range(g: &Game, a: PlayerId, b: PlayerId) -> bool {
    if a == b || !option_used(g) {
        return true;
    }
    let Some(n) = range_of(g, a) else {
        return true;
    };
    match g.multiplayer.range.within.get(&a) {
        Some(v) => v.contains(&b),
        None => {
            // Before any turn has begun: measure over the players in the game (and `b`).
            let seated: Vec<PlayerId> = g
                .player_ids()
                .into_iter()
                .filter(|q| g.player(*q).in_game() || *q == b || *q == a)
                .collect();
            seat_distance(&seated, a, b).is_some_and(|d| d <= n)
        }
    }
}

/// Whether object `id` is within player `p`'s range of influence (CR 801.2d): it's
/// controlled by a player within that range (a card in a zone where it has no controller
/// counts as its owner's, CR 108.4a; an ability is always its controller's, CR 113.8), or
/// it's a battle protected by such a player. An object that left the game with its owner
/// is judged as it last existed.
pub fn object_in_range(g: &Game, p: PlayerId, id: ObjectId) -> bool {
    if !option_used(g) {
        return true;
    }
    let o = g.obj(id);
    if left_with_owner(g, id) {
        return permanent_was_in_range(g, p, id);
    }
    // An ability isn't a card and has no owner; it's controlled by its controller (CR
    // 113.8), also once it has left the stack.
    let holder = match o.zone {
        _ if o.kind == ObjKind::StackAbility => o.controller,
        Zone::Battlefield | Zone::Stack | Zone::Command => o.controller,
        _ => o.owner,
    };
    if player_in_range(g, p, holder) {
        return true;
    }
    o.zone == Zone::Battlefield
        && o.is(CardType::Battle)
        && crate::battle::protector(g, id).is_some_and(|q| player_in_range(g, p, q))
}

/// Whether a player or object is within `p`'s range of influence.
pub fn entity_in_range(g: &Game, p: PlayerId, e: Entity) -> bool {
    match e {
        Entity::Player(q) => player_in_range(g, p, q),
        Entity::Object(o) => object_in_range(g, p, o),
    }
}

/// Whether the source's effects are exempt from the option: plane and phenomenon cards
/// in Planechase games other than Grand Melee (CR 801.18).
pub fn exempt_source(g: &Game, source: Option<ObjectId>) -> bool {
    let Some(s) = source else { return false };
    let Some(o) = g.try_obj(s) else { return false };
    let src = g.ability_source_of(s);
    let src = g.try_obj(src).unwrap_or(o);
    g.config.variant != Variant::GrandMelee
        && (src.chars.is(CardType::Plane) || src.chars.is(CardType::Phenomenon))
}

/// Whether a spell or ability controlled by `controller` (with source `source`) can
/// affect or see player `p` (CR 801.10, 801.11). One who has left the game is still known if
/// they were in range as the turn began (CR 800.4i, 801.2c).
pub fn sees_player(g: &Game, controller: PlayerId, source: Option<ObjectId>, p: PlayerId) -> bool {
    !option_used(g) || was_in_range(g, controller, p) || exempt_source(g, source)
}

/// Whether a spell or ability controlled by `controller` (with source `source`) can
/// affect or see object `id` (CR 801.10, 801.11).
pub fn sees_object(g: &Game, controller: PlayerId, source: Option<ObjectId>, id: ObjectId) -> bool {
    !option_used(g) || object_in_range(g, controller, id) || exempt_source(g, source)
}

/// Whether an object left the game with its owner (CR 800.4a): it stays its own last
/// known information, in no zone (`remove_player_objects`), and is judged as it last
/// existed, by the player who controlled it then (CR 603.6c, 603.10a, 801.7a).
fn left_with_owner(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    o.zone == Zone::Nowhere && g.multiplayer.departed.contains_key(&o.owner)
}

/// Whether an object that left the battlefield (or the game) was within `p`'s range as it
/// last existed there (CR 801.7a): by the player who controlled it, or, for a battle, by the
/// player who protected it (CR 801.2d).
fn permanent_was_in_range(g: &Game, p: PlayerId, id: ObjectId) -> bool {
    let o = g.obj(id);
    was_in_range(g, p, o.controller)
        || (o.is(CardType::Battle)
            && crate::battle::protector(g, id).is_some_and(|q| was_in_range(g, p, q)))
}

/// Whether an object involved in a trigger event is within `p`'s range, using the game
/// state before or after the event as appropriate (CR 801.7a). With its last known
/// information `lki` (given for an ability that looks back in time at it, CR 603.10a), as
/// it last existed: a permanent that left the battlefield by its controller there (or, a
/// battle, its protector, CR 801.2d), wherever it went (the command zone too, CR 903.9b, or
/// out of the game with its owner); a card that left a graveyard by its owner (CR 108.4a),
/// even if it went onto the battlefield or the stack under another player's control.
/// Otherwise after the event: an object now on the battlefield or stack (or in the command
/// zone) by its controller; one that left the stack by its controller there (an ability,
/// which has no owner, whether or not its last information is given); otherwise by its owner.
fn event_object_in_range(g: &Game, p: PlayerId, id: ObjectId, lki: Option<ObjectId>) -> bool {
    let last = lki.and_then(|l| g.try_obj(l));
    if let Some(l) = last.filter(|l| l.id != id && l.zone == Zone::Battlefield) {
        return permanent_was_in_range(g, p, l.id);
    }
    if let Some(l) = last.filter(|l| l.id != id && matches!(l.zone, Zone::Graveyard(_))) {
        return was_in_range(g, p, l.owner);
    }
    if left_with_owner(g, id) {
        return permanent_was_in_range(g, p, id);
    }
    let o = g.obj(id);
    if matches!(o.zone, Zone::Battlefield | Zone::Stack | Zone::Command) {
        return object_in_range(g, p, id);
    }
    // An ability that has resolved or been countered: by its controller (CR 113.8, 801.2).
    if o.kind == ObjKind::StackAbility {
        return was_in_range(g, p, o.controller);
    }
    if let Some(l) = last.filter(|l| matches!(l.zone, Zone::Battlefield | Zone::Stack)) {
        return was_in_range(g, p, l.controller);
    }
    was_in_range(g, p, o.owner)
}

/// CR 801.7: a triggered ability doesn't trigger unless its trigger event happens
/// entirely within the range of influence of its source's controller: every player and
/// object involved in the event is within it.
pub fn event_in_range(g: &Game, controller: PlayerId, info: &EventInfo) -> bool {
    // A player involved in the event may have just left the game (losing it): use the
    // game state before the event (CR 801.7a).
    // (A "one or more" event's players are all part of it, whichever is recorded first.)
    if info
        .player
        .iter()
        .chain(&info.players)
        .chain(&info.recipient)
        .any(|p| !was_in_range(g, controller, *p))
    {
        return false;
    }
    // The event's object as the trigger condition saw it: where it went, for an ability that
    // doesn't look back in time ("put into a graveyard from anywhere", never a
    // leaves-the-battlefield ability, CR 603.6c, 603.10), else as it last existed.
    if let Some(o) = info.object {
        let lki = info.lki.filter(|_| !info.seen_in_new_zone.contains(&o));
        if !event_object_in_range(g, controller, o, lki) {
            return false;
        }
    } else if let Some(l) = info.lki {
        if !event_object_in_range(g, controller, l, None) {
            return false;
        }
    }
    for o in info.other.iter().chain(info.spell.iter()) {
        if g.try_obj(*o).is_some() && !event_object_in_range(g, controller, *o, None) {
            return false;
        }
    }
    // The objects of a "one or more" batch, each judged as the event's own object is: in a
    // batch of zone changes (whose events record last known information), with the object
    // it was before the event, so a creature that died is judged as it last existed on the
    // battlefield, not as the card in its owner's graveyard (CR 801.7a); for an ability that
    // doesn't look back ("one or more land cards are put into your graveyard from
    // anywhere"), where it went. Each object as its own event was matched, so a batch whose
    // events matched alternatives of both kinds judges each one its own way.
    let zone_changes = info.lki.is_some();
    for o in &info.objects {
        let Some(x) = g.try_obj(*o) else {
            continue;
        };
        let before = if zone_changes && !info.seen_in_new_zone.contains(o) {
            x.prev
        } else {
            None
        };
        if !event_object_in_range(g, controller, *o, before) {
            return false;
        }
    }
    true
}

/// Whether a triggered ability that just triggered really does (CR 801.7).
pub fn trigger_in_range(g: &Game, t: &PendingTrigger) -> bool {
    if !option_used(g) || exempt_source(g, Some(t.source)) {
        return true;
    }
    // Only what the trigger condition names is part of the event. "Whenever [a creature]
    // becomes blocked" is the creature becoming blocked: the blockers are recorded for
    // reference, but they aren't part of it (unlike "becomes blocked by a creature"; CR
    // 801.7's example). See [`unnamed_parties`].
    if let crate::ability::AbilityKind::Triggered(ta) = &t.ability.kind {
        let unnamed = unnamed_parties(&ta.trigger, t.event.alternative);
        if unnamed != Unnamed::NONE {
            let mut ev = t.event.clone();
            if unnamed.player {
                ev.player = None;
                ev.players.clear();
            }
            if unnamed.others {
                ev.other = None;
                ev.objects.clear();
            }
            if unnamed.object {
                ev.object = None;
            }
            return event_in_range(g, t.controller, &ev);
        }
    }
    event_in_range(g, t.controller, &t.event)
}

/// The parties a trigger event records that its trigger condition doesn't name, which
/// aren't part of the event (CR 801.7).
#[derive(Clone, Copy, PartialEq, Eq)]
struct Unnamed {
    /// The event's player (`EventInfo::player`, `players`).
    player: bool,
    /// The other objects involved (`EventInfo::other`, `objects`).
    others: bool,
    /// The event's object itself: one "you lose control of", judged as it was before (CR
    /// 603.10d, 801.7a), so always within your range, whoever controls it now.
    object: bool,
}

impl Unnamed {
    /// Every party is part of the event.
    const NONE: Unnamed = Unnamed {
        player: false,
        others: false,
        object: false,
    };

    /// Those neither of two conditions names.
    fn and(self, o: Unnamed) -> Unnamed {
        Unnamed {
            player: self.player && o.player,
            others: self.others && o.others,
            object: self.object && o.object,
        }
    }
}

/// The parties of its event that trigger condition `t` doesn't name (CR 801.7):
///
/// * A creature attacking, blocking or becoming blocked, also "attacks and isn't blocked"
///   and "attacks alone": the condition names the creature alone, not what it attacks, the
///   other attackers, or the creature it blocks or is blocked by
///   (`range-combat-trigger-events`, `range-combat-conditions-combined`).
/// * A permanent being dealt damage: the permanent alone, not the source
///   (`range-damage-received-events`).
/// * A player being dealt damage: the player, not the source
///   (`range-player-damage-events`).
/// * A player, planeswalker or battle being attacked: that player, or the player defending
///   it, not the creatures attacking (`range-combat-trigger-events`).
/// * A permanent entering: the permanent alone, not the player it enters under, unless the
///   condition names its controller ("enters under an opponent's control"); a battle is
///   within range through its protector too, CR 801.2d
///   (`entering-event-includes-its-controller-for-range`).
/// * A permanent leaving the battlefield (dying, returning to a hand) or phasing in or out:
///   likewise the permanent alone, as it last existed there (CR 801.7a), unless the condition
///   names its controller. Its owner isn't judged ("put into an opponent's graveyard",
///   `leaving-event-owner-not-judged-for-range`).
/// * A permanent becoming tapped, being turned face up, having counters removed or being
///   lost control of: the permanent alone, not the player who did it, unless the condition
///   names that player ("whenever you tap ...": the `PlayerMatches` below).
///
/// Likewise for alternatives of them and qualifiers that don't name another party
/// ("attacks or blocks", "for the first time each turn", "during your turn"). A qualifier
/// with any other condition ("blocks or becomes blocked by one or more creatures", "attacks
/// a player and isn't blocked") may name another party, so every party stays part of the
/// event. Of alternatives ("becomes tapped or is dealt damage"), the one the event matched
/// (`alternative`, `EventInfo::alternative`) decides; with none recorded, a party is left
/// out only if no alternative names it.
fn unnamed_parties(t: &crate::ability::TriggerCond, alternative: Option<u8>) -> Unnamed {
    use crate::ability::{Condition, PlayerRef, TriggerCond as T, Value};
    let inner = |t: &T| unnamed_parties(t, alternative);
    match t {
        T::Attacks(_)
        | T::Blocks(_)
        | T::BecomesBlocked(_)
        | T::BlocksOrBecomesBlocked(_)
        | T::AttacksUnblocked(_)
        | T::AttacksAlone(_)
        | T::IsDealtDamage { .. } => Unnamed {
            player: true,
            others: true,
            object: false,
        },
        T::PlayerDealtDamage { .. } | T::IsAttacked(_) => Unnamed {
            player: false,
            others: true,
            object: false,
        },
        // (The objects of a "one or more" batch are the permanents that entered or left.)
        T::EntersBattlefield(f)
        | T::ZoneChange {
            filter: f,
            to: Some(crate::ability::ZoneKind::Battlefield),
            ..
        }
        | T::LeavesBattlefield(f)
        | T::Dies(f)
        | T::ZoneChange {
            filter: f,
            from: Some(crate::ability::ZoneKind::Battlefield),
            ..
        }
        | T::PhasesOut(f)
        | T::Phases { filter: f, .. } => Unnamed {
            player: !names_a_controller(f),
            others: false,
            object: false,
        },
        // (The player is the one who tapped it, turned it face up or removed the counters, or
        // who gained control of it.)
        T::BecomesTapped(_)
        | T::CountersRemoved { .. }
        | T::TurnedFaceUp(_)
        | T::LoseControl(_) => Unnamed {
            player: true,
            others: false,
            object: matches!(t, T::LoseControl(_)),
        },
        // (The outermost list's index: a list inside an alternative needs every one.)
        T::AnyOf(v) => match alternative.and_then(|i| v.get(i as usize)) {
            Some(matched) => unnamed_parties(matched, None),
            None => v
                .iter()
                .map(|c| unnamed_parties(c, None))
                .reduce(Unnamed::and)
                .unwrap_or(Unnamed::NONE),
        },
        T::Batched { trigger, .. }
        | T::FirstTimeEachTurn(trigger)
        | T::ThisTurn(trigger)
        | T::UntilYourNextTurn(trigger)
        | T::ThisCombat(trigger)
        | T::ForAsLongAs(trigger, _)
        | T::Noncombat(trigger) => inner(trigger),
        T::Where { trigger, cond } => match cond {
            Condition::YourTurn | Condition::NotYourTurn => inner(trigger),
            c if c.is_opponents_turn() => inner(trigger),
            // "Is dealt 3 or more damage" (but not "attacks with three or more creatures").
            Condition::Compare(Value::EventAmount, _, Value::Const(_))
                if is_dealt_damage(trigger) =>
            {
                inner(trigger)
            }
            // "Damage is dealt to one of the chosen players" (Sower of Discord) names the
            // event's player; so does "enchanted player is attacked".
            Condition::PlayerMatches(PlayerRef::TriggerPlayer, _) => inner(trigger).and(Unnamed {
                player: false,
                others: is_done_to(trigger),
                object: true,
            }),
            _ => Unnamed::NONE,
        },
        _ => Unnamed::NONE,
    }
}

/// Whether a trigger condition is about damage a permanent or player is dealt.
fn is_dealt_damage(t: &crate::ability::TriggerCond) -> bool {
    use crate::ability::TriggerCond as T;
    match t {
        T::IsDealtDamage { .. } | T::PlayerDealtDamage { .. } => true,
        T::Batched { trigger, .. } | T::Noncombat(trigger) => is_dealt_damage(trigger),
        _ => false,
    }
}

/// Whether a trigger condition names what something is done to and not what does it: being
/// dealt damage, or attacked.
fn is_done_to(t: &crate::ability::TriggerCond) -> bool {
    matches!(t, crate::ability::TriggerCond::IsAttacked(_)) || is_dealt_damage(t)
}

/// Whether a filter names the player who controls the object ("a creature an opponent
/// controls", "enters under an opponent's control"; "a creature you don't control" names
/// only you).
fn names_a_controller(f: &crate::ability::Filter) -> bool {
    use crate::ability::{Filter as F, PlayerRel};
    match f {
        F::ControlledBy(r) => !matches!(r, PlayerRel::Any | PlayerRel::NotYou),
        F::ControllerMatches(_) | F::ControlledByPlayer(_) => true,
        F::And(v) | F::Or(v) => v.iter().any(names_a_controller),
        _ => false,
    }
}

/// CR 801.8, 801.9: an Aura can't enchant, and an Equipment or Fortification can't be
/// attached to, an object or player outside its controller's range of influence.
pub fn attachment_in_range(g: &Game, attachment: ObjectId, to: Entity) -> bool {
    !option_used(g) || entity_in_range(g, g.obj(attachment).controller, to)
}

/// The opponents of `controller` who may be chosen to make a choice for a spell or
/// ability `controller` controls: those within `controller`'s range of influence
/// (CR 801.5a). If there are none, the closest opponent to `controller`'s left makes the
/// choice (CR 801.5c).
pub fn opponents_to_choose(g: &Game, controller: PlayerId) -> Vec<PlayerId> {
    let opps = g.opponents(controller);
    if !option_used(g) {
        return opps;
    }
    let near: Vec<PlayerId> = opps
        .iter()
        .copied()
        .filter(|q| player_in_range(g, controller, *q))
        .collect();
    if !near.is_empty() {
        return near;
    }
    closest_to_left(g, controller, |q| opps.contains(&q))
        .into_iter()
        .collect()
}

/// The closest player to `p`'s left (in turn order) for whom `ok` holds.
pub fn closest_to_left(g: &Game, p: PlayerId, ok: impl Fn(PlayerId) -> bool) -> Option<PlayerId> {
    let n = g.players.len();
    (1..n)
        .map(|i| PlayerId(((p.idx() + i) % n) as u8))
        .find(|q| g.player(*q).in_game() && ok(*q))
}

/// CR 801.12: the world rule applies to a world permanent only if other world permanents
/// are within its controller's range of influence. Of `worlds` (all world permanents),
/// the ones the world rule considers together with `w`.
pub fn worlds_considered(g: &Game, w: ObjectId, worlds: &[ObjectId]) -> Vec<ObjectId> {
    let c = g.obj(w).controller;
    worlds
        .iter()
        .copied()
        .filter(|o| *o == w || object_in_range(g, c, *o))
        .collect()
}

/// Whether a replacement or prevention effect controlled by `controller` (generated by
/// `source`) may apply to the event (CR 801.13): it can't affect objects or players
/// outside its controller's range of influence. An effect that prevents damage dealt by
/// a source affects only sources within that range, one that prevents damage dealt to a
/// permanent or player only recipients within it, and one that specifies neither applies
/// only if both are within it (CR 801.13b).
pub fn replacement_in_range(
    g: &Game,
    controller: PlayerId,
    source: Option<ObjectId>,
    def: &crate::ability::ReplacementDef,
    ev: &crate::replacement::ReplEvent,
) -> bool {
    use crate::ability::{Filter, PlayerFilter, ReplacementEvent};
    use crate::replacement::ReplEvent;
    if !option_used(g) || exempt_source(g, source) {
        return true;
    }
    let sees = |e: Entity| match e {
        Entity::Player(p) => player_in_range(g, controller, p),
        Entity::Object(o) => g.try_obj(o).is_some() && object_in_range(g, controller, o),
    };
    match ev {
        ReplEvent::Damage {
            source: s, target, ..
        } => {
            let (src_given, to_given) = match &def.event {
                ReplacementEvent::Damage {
                    source: sf,
                    to_players,
                    to_objects,
                    ..
                }
                | ReplacementEvent::NoncombatDamage {
                    source: sf,
                    to_players,
                    to_objects,
                } => (
                    !matches!(sf, Filter::Any),
                    to_players
                        .as_ref()
                        .is_some_and(|f| !matches!(f, PlayerFilter::Any))
                        || to_objects
                            .as_ref()
                            .is_some_and(|f| !matches!(f, Filter::Any)),
                ),
                // Effects on what damage does to a player concern the recipient.
                _ => (false, true),
            };
            let src_ok = sees(Entity::Object(*s));
            let to_ok = sees(*target);
            match (src_given, to_given) {
                (true, false) => src_ok,
                (false, true) => to_ok,
                _ => src_ok && to_ok,
            }
        }
        _ => repl_event_entities(g, ev).into_iter().all(sees),
    }
}

/// The objects and players a replaceable event affects.
fn repl_event_entities(g: &Game, ev: &crate::replacement::ReplEvent) -> Vec<Entity> {
    use crate::replacement::ReplEvent;
    match ev {
        ReplEvent::Move(m) => vec![Entity::Object(m.obj)],
        ReplEvent::Damage { source, target, .. } => vec![Entity::Object(*source), *target],
        ReplEvent::Draw { player }
        | ReplEvent::GainLife { player, .. }
        | ReplEvent::LoseLife { player, .. }
        | ReplEvent::LoseGame { player } => vec![Entity::Player(*player)],
        ReplEvent::AddCounters { target, .. } | ReplEvent::AddCountersTogether { target, .. } => {
            vec![*target]
        }
        ReplEvent::CreateTokens { controller, .. } => vec![Entity::Player(*controller)],
        ReplEvent::Destroy { obj, .. } => vec![Entity::Object(*obj)],
        ReplEvent::Action { player, object, .. } => {
            let mut v = vec![Entity::Player(*player)];
            v.extend(object.map(Entity::Object));
            v
        }
    }
    .into_iter()
    .filter(|e| match e {
        Entity::Object(o) => g.try_obj(*o).is_some(),
        Entity::Player(_) => true,
    })
    .collect()
}

/// CR 801.13a: if a replacement effect tries to cause a spell or ability to affect an
/// object or player outside that spell or ability's controller's range of influence, that
/// portion of the event does nothing. Whether the modified event `ev` may still happen:
/// damage is dealt by its source, and a zone change caused by a spell or ability is that
/// spell or ability's doing.
pub fn replaced_event_in_range(g: &Game, ev: &crate::replacement::ReplEvent) -> bool {
    use crate::replacement::ReplEvent;
    if !option_used(g) {
        return true;
    }
    let (cause, affected) = match ev {
        ReplEvent::Damage { source, target, .. } => (Some(*source), *target),
        ReplEvent::Move(m) => (m.source, Entity::Object(m.obj)),
        _ => return true,
    };
    let Some(cause) = cause.filter(|c| g.try_obj(*c).is_some()) else {
        return true;
    };
    if exempt_source(g, Some(cause)) {
        return true;
    }
    let controller = g.obj(cause).controller;
    match affected {
        Entity::Player(p) => player_in_range(g, controller, p),
        Entity::Object(o) => g.try_obj(o).is_none() || object_in_range(g, controller, o),
    }
}

/// CR 801.5c: if an effect requires a choice and no player who can make it is within its
/// controller's range of influence, the closest appropriate player to the controller's
/// left makes it. The player `who` would name if ranges didn't matter, closest to the
/// left.
pub fn closest_chooser(
    g: &Game,
    who: &crate::ability::PlayerRef,
    ctx: &crate::eval::Ctx,
) -> Option<PlayerId> {
    if !option_used(g) {
        return None;
    }
    let all = g.eval_players_unranged(who, ctx);
    closest_to_left(g, ctx.controller, |q| all.contains(&q))
}
