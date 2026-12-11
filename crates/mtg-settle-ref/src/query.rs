//! Read-only questions about a [`State`]: players, teams, APNAP order, functioning static
//! abilities, filters and the characteristics the state-based actions read.

use crate::model::*;

pub fn player(state: &State, id: PlayerId) -> Option<&Player> {
    state.players.iter().find(|p| p.id == id)
}

pub fn player_mut(state: &mut State, id: PlayerId) -> Option<&mut Player> {
    state.players.iter_mut().find(|p| p.id == id)
}

/// The player is still in the game (CR 800.4).
pub fn in_game(state: &State, id: PlayerId) -> bool {
    player(state, id).map(|p| !p.left_game).unwrap_or(false)
}

/// A player's team key: their team, or a team of their own (CR 102.3).
pub fn team_key(state: &State, id: PlayerId) -> (bool, u32) {
    match player(state, id).and_then(|p| p.team) {
        Some(t) => (true, t),
        None => (false, id),
    }
}

/// Teammates, or the same player (CR 102.3).
pub fn same_team(state: &State, a: PlayerId, b: PlayerId) -> bool {
    a == b || team_key(state, a) == team_key(state, b)
}

/// `b` is an opponent of `a` (CR 102.2, 102.3): any player not on `a`'s team.
pub fn is_opponent(state: &State, a: PlayerId, b: PlayerId) -> bool {
    !same_team(state, a, b)
}

/// `other` is within `of`'s range of influence (CR 801.2, 801.2b; no limit unless `of` has
/// a `range`).
pub fn player_in_range(state: &State, of: PlayerId, other: PlayerId) -> bool {
    of == other
        || match player(state, of).and_then(|p| p.range.as_ref()) {
            None => true,
            Some(r) => r.contains(&other),
        }
}

/// Object `o` is within `of`'s range of influence (CR 801.2d): its controller is (for a
/// card that has no controller, its owner, 108.4a), or it is a battle protected by a player
/// who is.
pub fn object_in_range(state: &State, of: PlayerId, o: &Object) -> bool {
    player_in_range(state, of, controller_of(o))
        || (has_type(o, CardType::Battle)
            && o.protector
                .map(|p| player_in_range(state, of, p))
                .unwrap_or(false))
}

/// The shared team turns option is used (CR 805.1: always in Two-Headed Giant).
pub fn shared_team_turns(state: &State) -> bool {
    state.variant.shared_team_turns || state.variant.two_headed_giant
}

/// The players still in the game, in turn order starting from the active player, or, if the
/// active player has left the game, from the next player in turn order (CR 101.4, 800.4j).
/// With shared team turns, team by team: the active team's players first, then each other
/// team's in turn order (CR 805.6).
pub fn apnap_order(state: &State) -> Vec<PlayerId> {
    let n = state.players.len();
    let start = state
        .players
        .iter()
        .position(|p| p.id == state.active_player)
        .unwrap_or(0);
    let mut order: Vec<PlayerId> = (0..n)
        .map(|i| &state.players[(start + i) % n.max(1)])
        .filter(|p| !p.left_game)
        .map(|p| p.id)
        .collect();
    if shared_team_turns(state) {
        let teams = team_units(state, &order);
        order = teams.into_iter().flatten().collect();
    }
    order
}

/// `order` grouped by team, each team at the place of its first player (stable within a
/// team).
pub fn team_units(state: &State, order: &[PlayerId]) -> Vec<Vec<PlayerId>> {
    let mut units: Vec<((bool, u32), Vec<PlayerId>)> = Vec::new();
    for &p in order {
        let k = team_key(state, p);
        match units.iter_mut().find(|(t, _)| *t == k) {
            Some((_, v)) => v.push(p),
            None => units.push((k, vec![p])),
        }
    }
    units.into_iter().map(|(_, v)| v).collect()
}

/// The next player in turn order after `from` (inclusive) who is still in the game.
pub fn next_in_game_from(state: &State, from: PlayerId) -> Option<PlayerId> {
    let n = state.players.len();
    let start = state.players.iter().position(|p| p.id == from)?;
    (0..n)
        .map(|i| &state.players[(start + i) % n])
        .find(|p| !p.left_game)
        .map(|p| p.id)
}

pub fn rel_matches(state: &State, rel: Rel, you: PlayerId, other: PlayerId) -> bool {
    match rel {
        Rel::Any => true,
        Rel::You => you == other,
        Rel::Opponent => is_opponent(state, you, other),
        Rel::NotYou => you != other,
    }
}

pub fn obj(state: &State, id: ObjId) -> Option<&Object> {
    state.objects.iter().find(|o| o.id == id)
}

pub fn obj_mut(state: &mut State, id: ObjId) -> Option<&mut Object> {
    state.objects.iter_mut().find(|o| o.id == id)
}

/// A phased-in permanent on the battlefield. Phased-out permanents are treated as though
/// they don't exist (CR 702.26b).
pub fn on_battlefield(o: &Object) -> bool {
    o.zone == Zone::Battlefield && !o.phased_out
}

pub fn is_permanent_on_battlefield(state: &State, id: ObjId) -> bool {
    obj(state, id).map(on_battlefield).unwrap_or(false)
}

/// The object's abilities function: a phased-in permanent, or an emblem, scheme, plane or
/// phenomenon in the command zone (CR 113.6p).
pub fn functioning(o: &Object) -> bool {
    on_battlefield(o)
        || (o.zone == Zone::Command
            && o.card_types.iter().any(|t| {
                matches!(
                    t,
                    CardType::Emblem | CardType::Scheme | CardType::Plane | CardType::Phenomenon
                )
            }))
}

/// The controller of an object for its abilities: a permanent's or spell's controller, an
/// emblem's or other command-zone object's; for a card in any other zone (which has no
/// controller), its owner (CR 108.4, 108.4a).
pub fn controller_of(o: &Object) -> PlayerId {
    match o.zone {
        Zone::Battlefield | Zone::Stack | Zone::Command => o.controller,
        _ => o.owner,
    }
}

pub fn has_type(o: &Object, t: CardType) -> bool {
    o.card_types.contains(&t)
}

pub fn has_subtype(o: &Object, s: &str) -> bool {
    o.subtypes.iter().any(|x| x == s)
}

pub fn has_supertype(o: &Object, s: Supertype) -> bool {
    o.supertypes.contains(&s)
}

pub fn counters(o: &Object, kind: &str) -> u32 {
    o.counters.get(kind).copied().unwrap_or(0)
}

/// Does `filter` match permanent `o`, for an ability controlled by `you` whose source is
/// `source`?
pub fn filter_matches(
    state: &State,
    filter: &Filter,
    o: &Object,
    you: PlayerId,
    source: ObjId,
) -> bool {
    filter_matches_pt(state, filter, o, you, source, true)
}

/// [`filter_matches`]; with `pt` false, power and toughness ranges are compared with the
/// power and toughness after counters only, without `modify_pt` (used for the filters and
/// conditions of static abilities, which power and toughness are computed from, so the
/// computation doesn't depend on itself).
fn filter_matches_pt(
    state: &State,
    filter: &Filter,
    o: &Object,
    you: PlayerId,
    source: ObjId,
    pt: bool,
) -> bool {
    if !filter.types.is_empty() && !filter.types.iter().any(|t| has_type(o, *t)) {
        return false;
    }
    if !filter.subtypes.is_empty() && !filter.subtypes.iter().any(|s| has_subtype(o, s)) {
        return false;
    }
    if !filter.supertypes.iter().all(|s| has_supertype(o, *s)) {
        return false;
    }
    if let Some(name) = &filter.name {
        if &o.name != name {
            return false;
        }
    }
    if !rel_matches(state, filter.controller, you, o.controller) {
        return false;
    }
    if !rel_matches(state, filter.owner, you, o.owner) {
        return false;
    }
    if !filter.colors.is_empty() && !filter.colors.iter().any(|c| o.colors.contains(c)) {
        return false;
    }
    if filter.not_colors.iter().any(|c| o.colors.contains(c)) {
        return false;
    }
    if let Some(kind) = &filter.without_counter {
        if counters(o, kind) > 0 {
            return false;
        }
    }
    if let Some(tok) = filter.token {
        if o.token != tok {
            return false;
        }
    }
    match filter.this {
        Some(true) if o.id != source => return false,
        Some(false) if o.id == source => return false,
        _ => {}
    }
    if let Some(kind) = &filter.with_counter {
        if counters(o, kind) == 0 {
            return false;
        }
    }
    if let Some(c) = &filter.counter_count {
        let r = Range {
            at_least: c.at_least,
            at_most: c.at_most,
        };
        if !r.contains(counters(o, &c.kind) as i64) {
            return false;
        }
    }
    if !filter
        .keywords
        .iter()
        .all(|k| o.keywords.iter().any(|x| x.eq_ignore_ascii_case(k)))
    {
        return false;
    }
    if let Some(a) = filter.attacking {
        if o.combat.attacking != a {
            return false;
        }
    }
    if let Some(b) = filter.blocking {
        if o.combat.blocking != b {
            return false;
        }
    }
    if !filter.any_of.is_empty()
        && !filter
            .any_of
            .iter()
            .any(|f| filter_matches_pt(state, f, o, you, source, pt))
    {
        return false;
    }
    if let Some(by) = filter.dealt_damage_by {
        let dealer = match by {
            DamagedBy::This => Some(source),
            DamagedBy::Attached => obj(state, source).and_then(|s| match s.attached_to {
                Some(Attachment::Object(t)) => Some(t),
                _ => None,
            }),
        };
        match dealer {
            Some(d) if o.damaged_by_this_turn.contains(&d) => {}
            _ => return false,
        }
    }
    if let Some(by_owner) = filter.controlled_by_owner {
        if (o.controller == o.owner) != by_owner {
            return false;
        }
    }
    if let Some(r) = &filter.power {
        let p = if pt { power(state, o) } else { base_power(o) };
        if !r.contains(p) {
            return false;
        }
    }
    if let Some(r) = &filter.toughness {
        let t = if pt {
            toughness(state, o)
        } else {
            base_toughness(o)
        };
        if !r.contains(t) {
            return false;
        }
    }
    true
}

/// A player's life total for effects and conditions: in Two-Headed Giant, the team's
/// (CR 810.9a).
pub fn life_of(state: &State, p: PlayerId) -> Option<i64> {
    if state.variant.two_headed_giant {
        if let Some(t) = player(state, p)
            .and_then(|x| x.team)
            .and_then(|t| state.teams.iter().find(|x| x.team == t))
        {
            return Some(t.life);
        }
    }
    player(state, p).map(|x| x.life)
}

/// Power and toughness after counters only (CR 122.1a), before `modify_pt`.
pub fn base_power(o: &Object) -> i64 {
    o.power + counters(o, "+1/+1") as i64 - counters(o, "-1/-1") as i64
}

pub fn base_toughness(o: &Object) -> i64 {
    o.toughness + counters(o, "+1/+1") as i64 - counters(o, "-1/-1") as i64
}

pub fn condition_holds(state: &State, cond: &Condition, you: PlayerId, source: ObjId) -> bool {
    match cond {
        Condition::YouControl { filter } => state.objects.iter().any(|o| {
            on_battlefield(o)
                && o.controller == you
                && filter_matches_pt(state, filter, o, you, source, false)
        }),
        Condition::ExactlyOnBattlefield { filter, count } => {
            state
                .objects
                .iter()
                .filter(|o| {
                    on_battlefield(o) && filter_matches_pt(state, filter, o, you, source, false)
                })
                .count() as u32
                == *count
        }
    }
}

/// Every functioning static ability whose condition holds, with its source.
pub fn active_statics(state: &State) -> Vec<(&Object, &StaticAbility)> {
    let mut v = Vec::new();
    for o in &state.objects {
        if !functioning(o) {
            continue;
        }
        for s in &o.statics {
            let ok = match &s.condition {
                None => true,
                Some(c) => condition_holds(state, c, o.controller, o.id),
            };
            if ok {
                v.push((o, s));
            }
        }
    }
    v
}

/// Toughness: the given value plus counters (CR 122.1a) plus this model's `modify_pt`
/// static abilities (layer 7c).
pub fn toughness(state: &State, o: &Object) -> i64 {
    let mut t = o.toughness + counters(o, "+1/+1") as i64 - counters(o, "-1/-1") as i64;
    for (src, s) in active_statics(state) {
        if let StaticEffect::ModifyPt {
            toughness: dt,
            affects,
            ..
        } = &s.effect
        {
            if on_battlefield(o)
                && object_in_range(state, src.controller, o)
                && filter_matches_pt(state, affects, o, src.controller, src.id, false)
            {
                t += dt;
            }
        }
    }
    t
}

pub fn power(state: &State, o: &Object) -> i64 {
    let mut p = o.power + counters(o, "+1/+1") as i64 - counters(o, "-1/-1") as i64;
    for (src, s) in active_statics(state) {
        if let StaticEffect::ModifyPt {
            power: dp, affects, ..
        } = &s.effect
        {
            if on_battlefield(o)
                && object_in_range(state, src.controller, o)
                && filter_matches_pt(state, affects, o, src.controller, src.id, false)
            {
                p += dp;
            }
        }
    }
    p
}

/// The player can't lose the game: they control a functioning "you can't lose the game"
/// ability, or (Two-Headed Giant) their teammate does (CR 810.8a).
pub fn cant_lose(state: &State, p: PlayerId) -> bool {
    active_statics(state).iter().any(|(src, s)| {
        matches!(s.effect, StaticEffect::CantLose)
            && (src.controller == p
                || (state.variant.two_headed_giant && same_team(state, src.controller, p)))
    })
}

/// "You don't lose the game for having 0 or less life" applies to `p`.
pub fn dont_lose_for_zero_life(state: &State, p: PlayerId) -> bool {
    active_statics(state).iter().any(|(src, s)| {
        matches!(s.effect, StaticEffect::DontLoseForZeroLife) && src.controller == p
    })
}

/// The instructions of a static loss replacement (the first form translated).
pub fn loss_instructions(effect: &StaticEffect) -> Option<Vec<LossInstruction>> {
    match effect {
        StaticEffect::LoseReplacement {
            shuffle_into_library,
            life_becomes,
        } => {
            let mut v = Vec::new();
            if *shuffle_into_library {
                v.push(LossInstruction::ShuffleIntoLibrary {
                    hand: true,
                    graveyard: true,
                    permanents: true,
                });
            }
            if let Some(life) = life_becomes {
                v.push(LossInstruction::LifeBecomes { life: *life });
            }
            Some(v)
        }
        StaticEffect::LossReplacement { instructions } => Some(instructions.clone()),
        _ => None,
    }
}

/// The "if you would lose the game, instead ..." replacements that apply to the loss of the
/// players `unit` (one player, or a Two-Headed Giant team losing together): for each, the
/// player who does it ("you"), which it is, and its instructions. Static abilities those
/// players control (in object order), then their one-shot effects, player by player.
pub fn loss_options(
    state: &State,
    unit: &[PlayerId],
) -> Vec<(PlayerId, LossReplacementRef, Vec<LossInstruction>)> {
    let mut v = Vec::new();
    for &p in unit {
        for (src, s) in active_statics(state) {
            if src.controller != p {
                continue;
            }
            if let Some(ins) = loss_instructions(&s.effect) {
                v.push((p, LossReplacementRef::Static { source: src.id }, ins));
            }
        }
        if let Some(pl) = player(state, p) {
            for (index, e) in pl.loss_replacements.iter().enumerate() {
                v.push((
                    p,
                    LossReplacementRef::Effect { player: p, index },
                    e.instructions.clone(),
                ));
            }
        }
    }
    v
}

/// The object is the source of a triggered ability (of `kind`, if given) that has triggered
/// but not yet left the stack: waiting to be put on the stack or on the stack.
pub fn source_of_pending_trigger(
    state: &State,
    source: ObjId,
    kind: impl Fn(&AbilityKind) -> bool,
) -> bool {
    state
        .pending_triggers
        .iter()
        .any(|t| t.source == source && kind(&t.kind))
        || state.stack.iter().any(|s| {
            s.kind == StackKind::TriggeredAbility && s.source == source && kind(&s.ability_kind)
        })
}

/// One more than the largest object id in use (by an object, named by an object's
/// attachment, enchant ability or damage record, or as the source or subject of
/// an ability on the stack or waiting, which may name an object that no longer exists), or
/// `state.next_id` if larger.
pub fn fresh_id(state: &mut State) -> ObjId {
    let max = state
        .objects
        .iter()
        .flat_map(|o| {
            let attached = match o.attached_to {
                Some(Attachment::Object(t)) => Some(t),
                _ => None,
            };
            let specific = match &o.enchant {
                Some(Enchant::Specific { object, .. }) => Some(*object),
                _ => None,
            };
            std::iter::once(o.id)
                .chain(o.damaged_by_this_turn.iter().copied())
                .chain(attached)
                .chain(specific)
        })
        .chain(state.stack.iter().map(|s| s.source))
        .chain(
            state
                .pending_triggers
                .iter()
                .flat_map(|t| std::iter::once(t.source).chain(t.about_object)),
        )
        .max()
        .unwrap_or(0);
    let id = state.next_id.max(max + 1);
    state.next_id = id + 1;
    id
}
