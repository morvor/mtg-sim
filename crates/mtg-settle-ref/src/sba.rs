//! One state-based-action check (CR 704.3): find every applicable state-based action in the
//! current state, make the choices they need (CR 101.4 order), then perform them all
//! simultaneously as a single event, and finally handle players leaving the game (CR 800.4a).

use crate::leave;
use crate::model::*;
use crate::policy::{ask, Answer, Decision, DecisionRecord, Policy};
use crate::query::*;
use std::collections::{BTreeMap, BTreeSet};

/// Events performed together, with the state to look back to for triggers (CR 603.10,
/// 704.8: last known information comes from the state before any of them were performed).
#[derive(Clone, Debug)]
pub struct Batch {
    pub lookback: State,
    pub performed: Vec<Performed>,
}

/// A removal of a permanent from the battlefield to its owner's graveyard, with every rule
/// that calls for it in this check.
#[derive(Default, Clone, Debug)]
struct Removal {
    rules: Vec<&'static str>,
    sacrifice: bool,
}

const DESTROY_RULES: [&str; 2] = ["704.5g", "704.5h"];

/// What one check found to do, before doing it.
#[derive(Default, Debug)]
struct Plan {
    losses: BTreeMap<PlayerId, Vec<LossReason>>,
    cease: Vec<(ObjId, &'static str)>,
    removals: BTreeMap<ObjId, Removal>,
    unattach: BTreeMap<ObjId, &'static str>,
    counters: Vec<(ObjId, String, u32, &'static str)>,
    dungeons: Vec<ObjId>,
    sectors: Vec<(ObjId, Sector)>,
    protectors: Vec<(ObjId, PlayerId, &'static str)>,
    speed: Vec<PlayerId>,
    commanders: Vec<ObjId>,
    schemes: Vec<ObjId>,
    planeswalks: Vec<(PlayerId, ObjId)>,
    /// Answers to `RegenerationReplacement`: true = the static ability, false = a shield.
    regen_static: BTreeMap<ObjId, bool>,
    /// Answers to `LossReplacement`, for every player of the losing unit.
    loss_choice: BTreeMap<PlayerId, usize>,
}

impl Plan {
    fn is_empty(&self) -> bool {
        self.losses.is_empty()
            && self.cease.is_empty()
            && self.removals.is_empty()
            && self.unattach.is_empty()
            && self.counters.is_empty()
            && self.dungeons.is_empty()
            && self.sectors.is_empty()
            && self.protectors.is_empty()
            && self.speed.is_empty()
            && self.commanders.is_empty()
            && self.schemes.is_empty()
            && self.planeswalks.is_empty()
    }

    fn remove(&mut self, id: ObjId, rule: &'static str) {
        let r = self.removals.entry(id).or_default();
        if !r.rules.contains(&rule) {
            r.rules.push(rule);
        }
    }
}

/// Perform one state-based-action check. Returns the batches performed: the simultaneous
/// state-based actions, then (if any player left the game) what leaving did. Empty if no
/// state-based action applied.
pub fn check(
    state: &mut State,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) -> Vec<Batch> {
    if state.game_over.is_some() {
        return Vec::new();
    }
    // Attachments to objects that are gone (or players who left) in the given state have
    // already become unattached when that happened (701.3d; reading 33): make it so first.
    let mut batches = Vec::new();
    let lookback = state.clone();
    let detached = detach_orphans(state, None);
    if !detached.is_empty() {
        batches.push(Batch {
            lookback,
            performed: detached,
        });
    }
    let plan = find(state, policy, decisions);
    // "Since the last time state-based actions were checked" (704.5b, 704.5h, 704.6d) now
    // starts again, whether or not anything is performed.
    for p in &mut state.players {
        p.drew_from_empty_library = false;
    }
    for o in &mut state.objects {
        o.deathtouch_damage = false;
        o.entered_zone_since_last_check = false;
    }
    if plan.is_empty() {
        return batches;
    }
    let lookback = state.clone();
    let (performed, losers) = perform(state, plan);
    batches.push(Batch {
        lookback,
        performed,
    });
    if !losers.is_empty() {
        batches.extend(
            leave::players_lose(state, &losers)
                .into_iter()
                .filter(|b| !b.performed.is_empty()),
        );
    }
    batches
}

fn find(state: &State, policy: &mut dyn Policy, decisions: &mut Vec<DecisionRecord>) -> Plan {
    let mut plan = Plan::default();
    find_losses(state, &mut plan);
    find_ceasing(state, &mut plan);
    find_creatures_and_planeswalkers(state, &mut plan);
    find_world_rule(state, &mut plan);
    find_attachments(state, &mut plan);
    find_counters(state, &mut plan);
    find_sagas_dungeons(state, &mut plan);
    find_battle_defense(state, &mut plan);
    find_speed(state, &mut plan);
    find_variants(state, &mut plan);
    // Choices, in APNAP order (CR 101.4): each player makes theirs in turn.
    for p in apnap_order(state) {
        choose_legend_rule(state, p, &mut plan, policy, decisions);
        choose_roles(state, p, &mut plan, policy, decisions);
        choose_protectors(state, p, &mut plan, policy, decisions);
        choose_commanders(state, p, &mut plan, policy, decisions);
        choose_regeneration(state, p, &mut plan, policy, decisions);
        choose_loss_replacement(state, p, &mut plan, policy, decisions);
    }
    choose_sectors(state, &mut plan, policy, decisions);
    plan
}

// ---------------------------------------------------------------------------------------
// Players (704.5a, 704.5b, 704.5c, 704.6a, 704.6b, 704.6c)

fn find_losses(state: &State, plan: &mut Plan) {
    let thg = state.variant.two_headed_giant;
    for p in state.players.iter().filter(|p| !p.left_game) {
        let mut reasons = Vec::new();
        if !thg && p.life <= 0 && !dont_lose_for_zero_life(state, p.id) {
            reasons.push(LossReason::ZeroLife);
        }
        if p.drew_from_empty_library {
            reasons.push(LossReason::DrewFromEmptyLibrary);
        }
        // 704.5c: ignored in Two-Headed Giant games (704.6b instead).
        if !thg && p.poison >= 10 {
            reasons.push(LossReason::Poison);
        }
        if state.variant.commander && p.commander_damage.values().any(|d| *d >= 21) {
            reasons.push(LossReason::CommanderDamage);
        }
        if thg {
            if let Some(t) = p
                .team
                .and_then(|t| state.teams.iter().find(|x| x.team == t))
            {
                // 810.8a's Transcendence example: one player's "you don't lose the game for
                // having 0 or less life" keeps the whole team from losing for its life total.
                let team_exempt = state
                    .players
                    .iter()
                    .filter(|m| !m.left_game && m.team == Some(t.team))
                    .any(|m| dont_lose_for_zero_life(state, m.id));
                if t.life <= 0 && !team_exempt {
                    reasons.push(LossReason::TeamZeroLife);
                }
                // 704.6b: fifteen, plus five for each player beyond the second (810.11).
                let size = state
                    .players
                    .iter()
                    .filter(|m| m.team == Some(t.team))
                    .count() as u32;
                if t.poison >= 15 + 5 * size.saturating_sub(2) {
                    reasons.push(LossReason::TeamPoison);
                }
            }
        }
        if !reasons.is_empty() {
            plan.losses.insert(p.id, reasons);
        }
    }
    // CR 810.8a: players win and lose only as a team.
    if thg {
        let losing: Vec<PlayerId> = plan.losses.keys().copied().collect();
        for l in losing {
            for mate in state.players.iter().filter(|m| !m.left_game) {
                if mate.id != l && same_team(state, l, mate.id) {
                    plan.losses
                        .entry(mate.id)
                        .or_insert_with(|| vec![LossReason::Teammate]);
                }
            }
        }
    }
    // "Can't lose the game" (Platinum Angel; with 810.8a for teams).
    plan.losses.retain(|p, _| !cant_lose(state, *p));
    // 809.5b: a team loses if its emperor loses — unless the emperor's loss is replaced
    // (reading 36).
    if state.variant.emperor {
        let emperors: Vec<PlayerId> = plan
            .losses
            .keys()
            .copied()
            .filter(|p| player(state, *p).map(|x| x.emperor).unwrap_or(false))
            .filter(|p| loss_options(state, &[*p]).is_empty())
            .collect();
        for e in emperors {
            for mate in state.players.iter().filter(|m| !m.left_game) {
                if mate.id != e && same_team(state, e, mate.id) && !cant_lose(state, mate.id) {
                    plan.losses
                        .entry(mate.id)
                        .or_insert_with(|| vec![LossReason::Emperor]);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Tokens and copies (704.5d, 704.5e)

fn find_ceasing(state: &State, plan: &mut Plan) {
    for o in &state.objects {
        if o.token && o.zone != Zone::Battlefield {
            plan.cease.push((o.id, "704.5d"));
        } else if o.spell_copy && o.zone != Zone::Stack {
            plan.cease.push((o.id, "704.5e"));
        } else if o.card_copy && o.zone != Zone::Stack && o.zone != Zone::Battlefield {
            plan.cease.push((o.id, "704.5e"));
        }
    }
}

// ---------------------------------------------------------------------------------------
// Creatures and planeswalkers (704.5f, 704.5g, 704.5h, 704.5i)

fn find_creatures_and_planeswalkers(state: &State, plan: &mut Plan) {
    for o in state.objects.iter().filter(|o| on_battlefield(o)) {
        if has_type(o, CardType::Creature) {
            let t = toughness(state, o);
            if t <= 0 {
                plan.remove(o.id, "704.5f");
            } else {
                // 702.12b: indestructible permanents aren't destroyed.
                if o.damage as i64 >= t && !o.indestructible {
                    plan.remove(o.id, "704.5g");
                }
                if o.deathtouch_damage && !o.indestructible {
                    plan.remove(o.id, "704.5h");
                }
            }
        }
        if has_type(o, CardType::Planeswalker) && counters(o, "loyalty") == 0 {
            plan.remove(o.id, "704.5i");
        }
    }
}

// ---------------------------------------------------------------------------------------
// Legend rule (704.5j) and world rule (704.5k)

fn legend_rule_applies(state: &State, o: &Object) -> bool {
    !active_statics(state)
        .iter()
        .any(|(src, s)| match &s.effect {
            StaticEffect::LegendRuleDoesntApply { affects } => {
                object_in_range(state, src.controller, o)
                    && filter_matches(state, affects, o, src.controller, src.id)
            }
            _ => false,
        })
}

fn choose_legend_rule(
    state: &State,
    player: PlayerId,
    plan: &mut Plan,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) {
    // Group this player's legendary permanents (that the rule applies to) by name, in order
    // of first appearance.
    let mut groups: Vec<(String, Vec<ObjId>)> = Vec::new();
    for o in state.objects.iter().filter(|o| {
        on_battlefield(o)
            && o.controller == player
            && has_supertype(o, Supertype::Legendary)
            && !o.name.is_empty()
    }) {
        if !legend_rule_applies(state, o) {
            continue;
        }
        match groups.iter_mut().find(|(n, _)| *n == o.name) {
            Some((_, v)) => v.push(o.id),
            None => groups.push((o.name.clone(), vec![o.id])),
        }
    }
    for (name, ids) in groups.into_iter().filter(|(_, v)| v.len() >= 2) {
        let keep = match ask(
            policy,
            decisions,
            Decision::LegendRule {
                player,
                name,
                options: ids.clone(),
            },
        ) {
            Answer::Object { id } => id,
            _ => ids[0],
        };
        for id in ids.into_iter().filter(|id| *id != keep) {
            plan.remove(id, "704.5j");
        }
    }
}

fn find_world_rule(state: &State, plan: &mut Plan) {
    let worlds: Vec<&Object> = state
        .objects
        .iter()
        .filter(|o| on_battlefield(o) && has_supertype(o, Supertype::World))
        .collect();
    if worlds.len() < 2 {
        return;
    }
    let since = |o: &Object| {
        if o.world_since == 0 {
            o.timestamp
        } else {
            o.world_since
        }
    };
    for o in &worlds {
        // 801.12: the rule applies to a permanent only if other world permanents are within
        // its controller's range of influence; it compares it with those.
        let near: Vec<&&Object> = worlds
            .iter()
            .filter(|w| w.id == o.id || object_in_range(state, o.controller, w))
            .collect();
        if near.len() < 2 {
            continue;
        }
        let newest = near.iter().map(|w| since(w)).max().unwrap_or(0);
        let tied = near.iter().filter(|w| since(w) == newest).count();
        // Keep the one that has had the supertype for the shortest time; on a tie, none.
        if since(o) != newest || tied > 1 {
            plan.remove(o.id, "704.5k");
        }
    }
}

// ---------------------------------------------------------------------------------------
// Attachments (704.5m, 704.5n, 704.5p, 704.5z)

fn protected_from(state: &State, prots: &[Protection], attached: &Object) -> bool {
    let _ = state;
    prots.iter().any(|p| match p {
        Protection::Everything => true,
        Protection::Color(c) => attached.colors.contains(c),
        Protection::CardType(t) => has_type(attached, *t),
        Protection::Subtype(s) => has_subtype(attached, s),
        Protection::Player(pl) => attached.controller == *pl,
    })
}

/// Can `aura` legally be attached where it is (CR 303.4c, 303.4d, 310.10, 702.16c, 801.8)?
pub fn aura_attachment_legal(state: &State, aura: &Object) -> bool {
    if has_type(aura, CardType::Creature) || has_type(aura, CardType::Battle) {
        return false;
    }
    // 801.8: not an object or player outside its controller's range of influence.
    let in_range = match aura.attached_to {
        Some(Attachment::Object(t)) => obj(state, t)
            .map(|o| object_in_range(state, aura.controller, o))
            .unwrap_or(true),
        Some(Attachment::Player(p)) => player_in_range(state, aura.controller, p),
        None => true,
    };
    if !in_range {
        return false;
    }
    let Some(enchant) = &aura.enchant else {
        return false;
    };
    match (aura.attached_to, enchant) {
        (None, _) => false,
        (Some(Attachment::Object(t)), Enchant::Permanent(filter)) => {
            if t == aura.id {
                return false;
            }
            match obj(state, t) {
                Some(target) if on_battlefield(target) => {
                    filter_matches(state, filter, target, aura.controller, aura.id)
                        && !protected_from(state, &target.protections, aura)
                }
                _ => false,
            }
        }
        (Some(Attachment::Object(t)), Enchant::CardInZone { zone, filter }) => {
            // A card in another zone is a new object once it moves (400.7): attached to an
            // id no longer there, the Aura is attached to nothing.
            *zone != Zone::Battlefield
                && match obj(state, t) {
                    Some(card) => {
                        card.zone == *zone
                            && filter_matches(state, filter, card, aura.controller, aura.id)
                    }
                    None => false,
                }
        }
        (Some(Attachment::Object(t)), Enchant::Specific { object, filter }) => {
            t == *object
                && t != aura.id
                && match obj(state, t) {
                    Some(target) if on_battlefield(target) => {
                        filter_matches(state, filter, target, aura.controller, aura.id)
                            && !protected_from(state, &target.protections, aura)
                    }
                    _ => false,
                }
        }
        (Some(Attachment::Player(p)), Enchant::Player(rel)) => match player(state, p) {
            Some(pl) if !pl.left_game => {
                rel_matches(state, *rel, aura.controller, p)
                    && !protected_from(state, &pl.protections, aura)
            }
            _ => false,
        },
        _ => false,
    }
}

/// Can Equipment or a Fortification legally be attached where it is (CR 301.5c, 301.6,
/// 702.16d)?
pub fn equipment_attachment_legal(state: &State, eq: &Object) -> bool {
    let Some(Attachment::Object(t)) = eq.attached_to else {
        return false;
    };
    if t == eq.id {
        return false;
    }
    let Some(target) = obj(state, t).filter(|o| on_battlefield(o)) else {
        return false;
    };
    // 801.9: not an object outside its controller's range of influence.
    if !object_in_range(state, eq.controller, target) {
        return false;
    }
    if protected_from(state, &target.protections, eq) {
        return false;
    }
    let creature = has_type(eq, CardType::Creature);
    let equips = has_subtype(eq, "Equipment")
        && has_type(target, CardType::Creature)
        && (!creature || eq.reconfigure);
    let fortifies =
        has_subtype(eq, "Fortification") && has_type(target, CardType::Land) && !creature;
    equips || fortifies
}

fn find_attachments(state: &State, plan: &mut Plan) {
    for o in state.objects.iter().filter(|o| on_battlefield(o)) {
        let is_aura = has_subtype(o, "Aura");
        let is_equipment = has_subtype(o, "Equipment") || has_subtype(o, "Fortification");
        // 704.5m: Auras. An attached Aura that's also a creature or a battle becomes
        // unattached first (704.5p below); the next check puts it into its owner's
        // graveyard as an Aura attached to nothing (303.4d "becomes unattached, then is put
        // into its owner's graveyard"; the Mycosynth Lattice and Encroaching Mycosynth
        // rulings: "It's unattached the next time state-based actions are checked, and then
        // immediately put into its owner's graveyard as a second state-based action").
        let aura_creature_attached = o.attached_to.is_some()
            && (has_type(o, CardType::Creature) || has_type(o, CardType::Battle));
        // 702.103f, an exception to 704.5m: a bestowed Aura attached to an illegal object or
        // player that is still there becomes unattached and ceases to be bestowed (one
        // attached to nothing, 702.103g, ceases to be bestowed in this check too).
        if is_aura && o.bestowed && !aura_attachment_legal(state, o) {
            plan.unattach.insert(o.id, "702.103f");
            continue;
        }
        if is_aura && !aura_creature_attached && !aura_attachment_legal(state, o) {
            plan.remove(o.id, "704.5m");
        }
        if o.attached_to.is_none() {
            continue;
        }
        // 704.5p: battles and creatures, and permanents that aren't Auras, Equipment or
        // Fortifications, become unattached.
        if has_type(o, CardType::Battle) || has_type(o, CardType::Creature) {
            plan.unattach.insert(o.id, "704.5p");
        } else if !is_aura && !is_equipment {
            plan.unattach.insert(o.id, "704.5p");
        } else if is_equipment && !is_aura && !equipment_attachment_legal(state, o) {
            // 704.5n: Equipment or Fortification attached to an illegal permanent or a player.
            plan.unattach.insert(o.id, "704.5n");
        }
    }
    // 704.5z: Roles.
    let mut roles: BTreeMap<(ObjId, PlayerId), Vec<&Object>> = BTreeMap::new();
    for o in state
        .objects
        .iter()
        .filter(|o| on_battlefield(o) && has_subtype(o, "Role"))
    {
        if let Some(Attachment::Object(t)) = o.attached_to {
            roles.entry((t, o.controller)).or_default().push(o);
        }
    }
    for ((_, _), rs) in roles.into_iter().filter(|(_, v)| v.len() >= 2) {
        let newest = rs.iter().map(|o| o.timestamp).max().unwrap_or(0);
        for o in &rs {
            // Ties at the newest timestamp are settled by a choice (choose_roles).
            if o.timestamp != newest {
                plan.remove(o.id, "704.5z");
            }
        }
    }
}

fn choose_roles(
    state: &State,
    player: PlayerId,
    plan: &mut Plan,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) {
    let mut roles: BTreeMap<ObjId, Vec<&Object>> = BTreeMap::new();
    for o in state
        .objects
        .iter()
        .filter(|o| on_battlefield(o) && has_subtype(o, "Role") && o.controller == player)
    {
        if let Some(Attachment::Object(t)) = o.attached_to {
            roles.entry(t).or_default().push(o);
        }
    }
    for (target, rs) in roles.into_iter().filter(|(_, v)| v.len() >= 2) {
        let newest = rs.iter().map(|o| o.timestamp).max().unwrap_or(0);
        let tied: Vec<ObjId> = rs
            .iter()
            .filter(|o| o.timestamp == newest)
            .map(|o| o.id)
            .collect();
        if tied.len() < 2 {
            continue;
        }
        let keep = match ask(
            policy,
            decisions,
            Decision::RoleToKeep {
                player,
                attached_to: target,
                options: tied.clone(),
            },
        ) {
            Answer::Object { id } => id,
            _ => tied[0],
        };
        for id in tied.into_iter().filter(|id| *id != keep) {
            plan.remove(id, "704.5z");
        }
    }
}

// ---------------------------------------------------------------------------------------
// Counters (704.5q, 704.5r)

fn find_counters(state: &State, plan: &mut Plan) {
    for o in state.objects.iter().filter(|o| on_battlefield(o)) {
        let plus = counters(o, "+1/+1");
        let minus = counters(o, "-1/-1");
        let n = plus.min(minus);
        if n > 0 {
            plan.counters.push((o.id, "+1/+1".into(), n, "704.5q"));
            plan.counters.push((o.id, "-1/-1".into(), n, "704.5q"));
        }
        for (kind, max) in &o.max_counters {
            let mut have = counters(o, kind);
            if kind == "+1/+1" || kind == "-1/-1" {
                have -= n;
            }
            if have > *max {
                plan.counters
                    .push((o.id, kind.clone(), have - max, "704.5r"));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Sagas (704.5s) and dungeons (704.5t)

fn chapters(o: &Object) -> Vec<u32> {
    o.triggers
        .iter()
        .filter_map(|t| match t.event {
            TriggerEvent::Chapter { chapter } => Some(chapter),
            _ => None,
        })
        .collect()
}

/// A Saga's final chapter number (CR 715.2d), if it has chapter abilities.
pub fn final_chapter(o: &Object) -> Option<u32> {
    chapters(o).into_iter().max()
}

fn find_sagas_dungeons(state: &State, plan: &mut Plan) {
    for o in &state.objects {
        if on_battlefield(o) && has_subtype(o, "Saga") {
            if let Some(fin) = final_chapter(o) {
                let chapter_pending = source_of_pending_trigger(state, o.id, |k| {
                    matches!(k, AbilityKind::Chapter { .. })
                });
                if counters(o, "lore") >= fin && !chapter_pending {
                    plan.remove(o.id, "704.5s");
                    if let Some(r) = plan.removals.get_mut(&o.id) {
                        r.sacrifice = true;
                    }
                }
            }
        }
        if o.zone == Zone::Command
            && has_type(o, CardType::Dungeon)
            && o.venture_on_bottommost_room
            && !source_of_pending_trigger(state, o.id, |k| matches!(k, AbilityKind::Room))
        {
            plan.dungeons.push(o.id);
        }
    }
}

// ---------------------------------------------------------------------------------------
// Battles (704.5v, 704.5w, 704.5x, 704.5y)

fn find_battle_defense(state: &State, plan: &mut Plan) {
    for o in state
        .objects
        .iter()
        .filter(|o| on_battlefield(o) && has_type(o, CardType::Battle))
    {
        if counters(o, "defense") == 0 {
            if has_subtype(o, "Siege") {
                if !source_of_pending_trigger(state, o.id, |_| true) {
                    plan.remove(o.id, "704.5v");
                }
            } else {
                plan.remove(o.id, "704.5w");
            }
        }
    }
}

/// The players who could be `battle`'s protector (CR 310.9a, 310.12a): for a Siege, its
/// controller's opponents; for a battle with no battle type, its controller; for any other
/// battle type (none exist, CR 205.3q), any player.
fn protector_candidates(state: &State, battle: &Object) -> Vec<PlayerId> {
    // 801.5a: a player chooses a player within their range of influence.
    let in_game: Vec<PlayerId> = state
        .players
        .iter()
        .filter(|p| !p.left_game && player_in_range(state, battle.controller, p.id))
        .map(|p| p.id)
        .collect();
    if has_subtype(battle, "Siege") {
        in_game
            .into_iter()
            .filter(|p| is_opponent(state, battle.controller, *p))
            .collect()
    } else if battle.subtypes.is_empty() {
        in_game
            .into_iter()
            .filter(|p| *p == battle.controller)
            .collect()
    } else {
        in_game
    }
}

fn choose_protectors(
    state: &State,
    player: PlayerId,
    plan: &mut Plan,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) {
    for b in state
        .objects
        .iter()
        .filter(|o| on_battlefield(o) && has_type(o, CardType::Battle) && o.controller == player)
    {
        if plan.removals.contains_key(&b.id) {
            continue; // put into the graveyard by this check anyway
        }
        let candidates = protector_candidates(state, b);
        let rule = match b.protector {
            // 704.5x: no player in the game is its protector, and it isn't being attacked.
            None => (!b.combat.attacked).then_some("704.5x"),
            Some(p) if !in_game(state, p) => (!b.combat.attacked).then_some("704.5x"),
            // 704.5y: its protector can't be its protector.
            Some(p) => (!candidates.contains(&p)).then_some("704.5y"),
        };
        let Some(rule) = rule else { continue };
        if candidates.is_empty() {
            plan.remove(b.id, rule);
            continue;
        }
        let chosen = match ask(
            policy,
            decisions,
            Decision::Protector {
                player,
                battle: b.id,
                options: candidates.clone(),
            },
        ) {
            Answer::Player { id } => id,
            _ => candidates[0],
        };
        plan.protectors.push((b.id, chosen, rule));
    }
}

// ---------------------------------------------------------------------------------------
// Space sculptor (704.5u) and speed (704.5aa)

fn choose_sectors(
    state: &State,
    plan: &mut Plan,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) {
    let sculptors: Vec<&Object> = state
        .objects
        .iter()
        .filter(|o| on_battlefield(o) && o.space_sculptor)
        .collect();
    if sculptors.is_empty() {
        return;
    }
    let unsectored: Vec<&Object> = state
        .objects
        .iter()
        .filter(|o| on_battlefield(o) && has_type(o, CardType::Creature) && o.sector.is_none())
        .collect();
    let controls_sculptor = |p: PlayerId| sculptors.iter().any(|s| s.controller == p);
    let order = apnap_order(state);
    // First the players who don't control a space sculptor permanent, then the others; each
    // group in APNAP order (CR 101.4; the Space Beleren ruling says "in turn order").
    for first_group in [true, false] {
        for &p in &order {
            if controls_sculptor(p) == first_group {
                continue;
            }
            for c in unsectored.iter().filter(|c| c.controller == p) {
                let sector = match ask(
                    policy,
                    decisions,
                    Decision::Sector {
                        player: p,
                        object: c.id,
                    },
                ) {
                    Answer::Sector { sector } => sector,
                    _ => Sector::Alpha,
                };
                plan.sectors.push((c.id, sector));
            }
        }
    }
}

fn find_speed(state: &State, plan: &mut Plan) {
    for p in state.players.iter().filter(|p| !p.left_game) {
        if p.speed.is_none()
            && state
                .objects
                .iter()
                .any(|o| on_battlefield(o) && o.controller == p.id && o.start_your_engines)
        {
            plan.speed.push(p.id);
        }
    }
}

// ---------------------------------------------------------------------------------------
// Variants (704.6d, 704.6e, 704.6f; 704.6a-c are in find_losses)

fn find_variants(state: &State, plan: &mut Plan) {
    if state.variant.archenemy {
        let scheme_trigger = state.pending_triggers.iter().any(|t| t.from_scheme)
            || state
                .stack
                .iter()
                .any(|s| s.kind == StackKind::TriggeredAbility && s.from_scheme);
        if !scheme_trigger {
            for o in &state.objects {
                if o.zone == Zone::Command
                    && has_type(o, CardType::Scheme)
                    && o.face_up
                    && !has_supertype(o, Supertype::Ongoing)
                {
                    plan.schemes.push(o.id);
                }
            }
        }
    }
    if state.variant.planechase {
        for o in &state.objects {
            if o.zone == Zone::Command
                && has_type(o, CardType::Phenomenon)
                && o.face_up
                && !source_of_pending_trigger(state, o.id, |_| true)
            {
                let pc = state
                    .players
                    .iter()
                    .find(|p| p.planar_controller && !p.left_game)
                    .map(|p| p.id)
                    .unwrap_or(state.active_player);
                plan.planeswalks.push((pc, o.id));
            }
        }
    }
}

fn choose_commanders(
    state: &State,
    player: PlayerId,
    plan: &mut Plan,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) {
    if !state.variant.commander {
        return;
    }
    for o in state.objects.iter().filter(|o| {
        o.owner == player
            && o.commander.is_some()
            && matches!(o.zone, Zone::Graveyard | Zone::Exile)
            && o.entered_zone_since_last_check
    }) {
        if let Answer::Yes { yes: true } = ask(
            policy,
            decisions,
            Decision::CommanderToCommandZone {
                player,
                object: o.id,
            },
        ) {
            plan.commanders.push(o.id);
        }
    }
}

// ---------------------------------------------------------------------------------------
// Loss replacements (614, 616.1, 704.7)

/// The players whose losses one replacement replaces together with `p`'s: `p`, or in
/// Two-Headed Giant every teammate losing in this check (810.8a; Lich's Mirror ruling).
fn loss_unit(state: &State, plan: &Plan, p: PlayerId) -> Vec<PlayerId> {
    if state.variant.two_headed_giant {
        plan.losses
            .keys()
            .copied()
            .filter(|q| same_team(state, p, *q))
            .collect()
    } else {
        vec![p]
    }
}

/// CR 616.1: `player` would lose and two or more loss replacements apply: they choose one.
/// For a Two-Headed Giant team, its first player in APNAP order chooses (reading 21).
fn choose_loss_replacement(
    state: &State,
    player: PlayerId,
    plan: &mut Plan,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) {
    if !plan.losses.contains_key(&player) || plan.loss_choice.contains_key(&player) {
        return;
    }
    let unit = loss_unit(state, plan, player);
    let options = loss_options(state, &unit);
    if options.len() < 2 {
        return;
    }
    let index = match ask(
        policy,
        decisions,
        Decision::LossReplacement {
            player,
            options: options.iter().map(|(_, r, _)| r.clone()).collect(),
        },
    ) {
        Answer::Index { index } => index,
        _ => 0,
    };
    for q in unit {
        plan.loss_choice.insert(q, index);
    }
}

// ---------------------------------------------------------------------------------------
// Regeneration (701.19)

/// The source of a functioning "if [this] would be destroyed, regenerate it" static ability
/// that applies to `o` (CR 701.19b).
pub fn static_regeneration(state: &State, o: &Object) -> Option<ObjId> {
    if !on_battlefield(o) {
        return None;
    }
    active_statics(state)
        .into_iter()
        .find_map(|(src, s)| match &s.effect {
            StaticEffect::Regenerate { affects }
                if object_in_range(state, src.controller, o)
                    && filter_matches(state, affects, o, src.controller, src.id) =>
            {
                Some(src.id)
            }
            _ => None,
        })
}

/// A removal replaced by regeneration: every rule moving it is a destruction (704.5g/h;
/// reading 17) and it can be regenerated (701.19c).
fn regenerable(state: &State, id: ObjId, removal: &Removal) -> bool {
    removal.rules.iter().all(|r| DESTROY_RULES.contains(r))
        && obj(state, id)
            .map(|o| !o.cant_be_regenerated)
            .unwrap_or(false)
}

/// CR 616.1: a permanent of `player`'s that would be destroyed, with both a static
/// regeneration ability and a regeneration shield applying: they choose which.
fn choose_regeneration(
    state: &State,
    player: PlayerId,
    plan: &mut Plan,
    policy: &mut dyn Policy,
    decisions: &mut Vec<DecisionRecord>,
) {
    let both: Vec<ObjId> = plan
        .removals
        .iter()
        .filter(|(id, r)| regenerable(state, **id, r))
        .filter_map(|(id, _)| obj(state, *id))
        .filter(|o| {
            o.controller == player
                && o.regeneration_shields > 0
                && static_regeneration(state, o).is_some()
        })
        .map(|o| o.id)
        .collect();
    for id in both {
        let yes = matches!(
            ask(
                policy,
                decisions,
                Decision::RegenerationReplacement { player, object: id },
            ),
            Answer::Yes { yes: true }
        );
        plan.regen_static.insert(id, yes);
    }
}

// ---------------------------------------------------------------------------------------
// Performing

/// Move object `id` to `to` as a new object (CR 400.7). Returns the event, or `None` if it
/// doesn't move: a token that has left the battlefield can't change zones again and stays
/// where it is (CR 111.8), until the next check has it cease to exist (704.5d).
pub fn move_object(state: &mut State, id: ObjId, to: Zone, sacrificed: bool) -> Option<Event> {
    if obj(state, id).is_some_and(|o| o.token && o.zone != Zone::Battlefield) {
        return None;
    }
    let new_id = fresh_id(state);
    let o = obj_mut(state, id)?;
    let lki = Box::new(o.clone());
    let from = o.zone;
    // A transformed permanent leaving the battlefield has its front face elsewhere (712.6a);
    // a bestowed Aura that changes zones is a new object, not bestowed (702.103b, 400.7).
    if o.transformed {
        turn_over(o);
    }
    if o.bestowed {
        cease_to_be_bestowed(o);
    }
    o.id = new_id;
    o.zone = to;
    o.controller = o.owner;
    o.default_controller = None;
    o.damage = 0;
    o.damaged_by_this_turn.clear();
    o.deathtouch_damage = false;
    o.regeneration_shields = 0;
    o.counters.clear();
    o.attached_to = None;
    o.tapped = false;
    o.phased_out = false;
    o.protector = None;
    o.sector = None;
    o.combat = CombatStatus::default();
    o.entered_zone_since_last_check = true;
    o.face_up = !matches!(to, Zone::SchemeDeck | Zone::PlanarDeck | Zone::Library);
    Some(Event::ZoneChange {
        object: id,
        new_id,
        from,
        to,
        sacrificed,
        lki,
    })
}

/// The source of a loss replacement, if it is still the object it was and where its
/// ability functioned (a permanent, or an emblem in the command zone).
fn source_in_place(state: &State, source: Option<ObjId>) -> Option<ObjId> {
    let id = source?;
    obj(state, id).filter(|o| functioning(o)).map(|o| o.id)
}

/// Do one instruction of a loss replacement for player `p` ("you").
fn perform_loss_instruction(
    state: &mut State,
    p: PlayerId,
    source: Option<ObjId>,
    ins: &LossInstruction,
    out: &mut Vec<Performed>,
) {
    let push = |out: &mut Vec<Performed>, event: Event| {
        out.push(Performed {
            rule: "704.7".to_string(),
            event,
        })
    };
    let set_life = |state: &mut State, life: i64, out: &mut Vec<Performed>| {
        if state.variant.two_headed_giant {
            if let Some(t) = player(state, p).and_then(|x| x.team) {
                if let Some(tt) = state.teams.iter_mut().find(|x| x.team == t) {
                    tt.life = life;
                }
            }
        }
        if let Some(pl) = player_mut(state, p) {
            pl.life = life;
        }
        push(out, Event::LifeBecame { player: p, life });
    };
    match ins {
        LossInstruction::ExileSource => {
            if let Some(id) = source_in_place(state, source) {
                if let Some(e) = move_object(state, id, Zone::Exile, false) {
                    push(out, e);
                }
            }
        }
        LossInstruction::ExileSourceReturnTransformed => {
            let Some(id) = source_in_place(state, source) else {
                return;
            };
            let Some(e) = move_object(state, id, Zone::Exile, false) else {
                return;
            };
            let exiled = match &e {
                Event::ZoneChange { new_id, .. } => *new_id,
                _ => return,
            };
            push(out, e);
            // 712.11a: a card with no other face stays in exile; 712.11b: so does one that
            // would enter with an instant or sorcery face up.
            let can_enter = obj(state, exiled)
                .and_then(|o| o.other_face.as_ref())
                .is_some_and(|f| {
                    !f.card_types.contains(&CardType::Instant)
                        && !f.card_types.contains(&CardType::Sorcery)
                });
            if !can_enter {
                return;
            }
            // 111.8: a token stays in exile too (`move_object` doesn't move it).
            if let Some(e) = move_object(state, exiled, Zone::Battlefield, false) {
                if let Event::ZoneChange { new_id, .. } = &e {
                    if let Some(o) = obj_mut(state, *new_id) {
                        turn_over(o);
                        o.controller = p;
                        o.default_controller = Some(p);
                    }
                }
                push(out, e);
            }
        }
        LossInstruction::RemoveSource => {
            if let Some(id) = source_in_place(state, source) {
                state.objects.retain(|o| o.id != id);
                push(out, Event::CeasedToExist { object: id });
            }
        }
        LossInstruction::ShuffleIntoLibrary {
            hand,
            graveyard,
            permanents,
        } => {
            let ids: Vec<ObjId> = state
                .objects
                .iter()
                .filter(|o| {
                    // Phased-out permanents are treated as though they don't exist (702.26b).
                    o.owner == p
                        && !o.entered_zone_since_last_check
                        && ((*permanents && on_battlefield(o) && object_in_range(state, p, o))
                            || (*hand && o.zone == Zone::Hand)
                            || (*graveyard && o.zone == Zone::Graveyard))
                })
                .map(|o| o.id)
                .collect();
            for id in ids {
                if let Some(e) = move_object(state, id, Zone::Library, false) {
                    push(out, e);
                }
            }
        }
        LossInstruction::LifeBecomes { life } => set_life(state, *life, out),
        LossInstruction::LifeBecomesStarting => {
            // 103.4a: a Two-Headed Giant team's starting life total is 30.
            let life = if state.variant.two_headed_giant {
                30
            } else {
                player(state, p).map(|x| x.starting_life).unwrap_or(20)
            };
            set_life(state, life, out)
        }
        LossInstruction::LosePoisonCounters => {
            if state.variant.two_headed_giant {
                if let Some(t) = player(state, p).and_then(|x| x.team) {
                    if let Some(tt) = state.teams.iter_mut().find(|x| x.team == t) {
                        tt.poison = 0;
                    }
                }
            }
            if let Some(pl) = player_mut(state, p) {
                pl.poison = 0;
            }
            push(out, Event::PoisonCountersLost { player: p });
        }
        LossInstruction::Draw { cards } => push(
            out,
            Event::CardsDrawn {
                player: p,
                cards: *cards,
            },
        ),
    }
}

/// CR 701.3d: a permanent attached to an object that left its zone (no longer in the state:
/// every zone change makes a new object, 400.7), or to a player who left the game, has
/// become unattached from it; a bestowed Aura that becomes unattached ceases to be bestowed
/// (702.103f's first sentence). Done as part of the event that moved the object (its
/// `unattached` event has rule `701.3d`), with last known information from `before` if
/// given. An Aura so unattached is then put into the graveyard by the next check (704.5m).
pub fn detach_orphans(state: &mut State, before: Option<&State>) -> Vec<Performed> {
    let orphans: Vec<ObjId> = state
        .objects
        .iter()
        .filter(|o| on_battlefield(o))
        .filter(|o| match o.attached_to {
            Some(Attachment::Object(t)) => obj(state, t).is_none(),
            Some(Attachment::Player(p)) => !in_game(state, p),
            None => false,
        })
        .map(|o| o.id)
        .collect();
    let mut out = Vec::new();
    for id in orphans {
        let lki = before
            .and_then(|b| obj(b, id))
            .or_else(|| obj(state, id))
            .cloned()
            .map(Box::new);
        let Some(o) = obj_mut(state, id) else {
            continue;
        };
        let lki = lki.unwrap_or_else(|| Box::new(o.clone()));
        if let Some(from) = o.attached_to.take() {
            out.push(Performed {
                rule: "701.3d".into(),
                event: Event::Unattached {
                    object: id,
                    from,
                    lki,
                },
            });
        }
        if o.bestowed {
            cease_to_be_bestowed(o);
            out.push(Performed {
                rule: "702.103f".into(),
                event: Event::CeasedToBeBestowed { object: id },
            });
        }
    }
    out
}

/// A bestowed Aura ceases to be bestowed (CR 702.103e-g): the effect making it an Aura ends;
/// it has its creature characteristics (`bestow_creature`, or the Aura's without the Aura
/// subtype and enchant ability, plus the creature type).
pub fn cease_to_be_bestowed(o: &mut Object) {
    if !o.bestowed {
        return;
    }
    o.bestowed = false;
    match o.bestow_creature.take() {
        Some(f) => {
            let f = *f;
            o.name = f.name;
            o.card_types = f.card_types;
            o.supertypes = f.supertypes;
            o.subtypes = f.subtypes;
            o.colors = f.colors;
            o.power = f.power;
            o.toughness = f.toughness;
            o.keywords = f.keywords;
            o.enchant = f.enchant;
            o.statics = f.statics;
            o.triggers = f.triggers;
        }
        None => {
            o.subtypes.retain(|s| s != "Aura");
            o.enchant = None;
            if !o.card_types.contains(&CardType::Creature) {
                o.card_types.push(CardType::Creature);
            }
        }
    }
}

/// Turn a double-faced object over (CR 701.27a, 712.11a): its other face becomes its
/// characteristics, and its current ones the other face. A planeswalker face gets its
/// printed loyalty in loyalty counters (306.5b) — it is entering the battlefield.
pub fn turn_over(o: &mut Object) {
    let Some(face) = o.other_face.take() else {
        return;
    };
    let current = Face {
        name: std::mem::take(&mut o.name),
        card_types: std::mem::take(&mut o.card_types),
        supertypes: std::mem::take(&mut o.supertypes),
        subtypes: std::mem::take(&mut o.subtypes),
        colors: std::mem::take(&mut o.colors),
        power: o.power,
        toughness: o.toughness,
        loyalty: None,
        keywords: std::mem::take(&mut o.keywords),
        enchant: o.enchant.take(),
        statics: std::mem::take(&mut o.statics),
        triggers: std::mem::take(&mut o.triggers),
    };
    let f = *face;
    o.name = f.name;
    o.card_types = f.card_types;
    o.supertypes = f.supertypes;
    o.subtypes = f.subtypes;
    o.colors = f.colors;
    o.power = f.power;
    o.toughness = f.toughness;
    o.keywords = f.keywords;
    o.enchant = f.enchant;
    o.statics = f.statics;
    o.triggers = f.triggers;
    if let Some(l) = f.loyalty {
        o.counters.insert("loyalty".into(), l);
    }
    o.other_face = Some(Box::new(current));
    o.transformed = !o.transformed;
}

fn perform(state: &mut State, plan: Plan) -> (Vec<Performed>, Vec<PlayerId>) {
    // 704.8: last known information comes from the state before any of these actions.
    let before = state.clone();
    let lki_of = |id: ObjId| obj(&before, id).cloned().map(Box::new);
    let mut out = Vec::new();
    let push = |out: &mut Vec<Performed>, rule: &str, event: Event| {
        out.push(Performed {
            rule: rule.to_string(),
            event,
        })
    };

    // Game losses, with "if you would lose the game, instead" replacements (704.7: one
    // replacement replaces every loss of that player — or team, 810.8a — at once).
    let mut losers: Vec<PlayerId> = Vec::new();
    let mut handled: BTreeSet<PlayerId> = BTreeSet::new();
    let mut replacement_moves: Vec<(PlayerId, LossReplacementRef, Vec<LossInstruction>)> =
        Vec::new();
    for &p in plan.losses.keys() {
        if handled.contains(&p) {
            continue;
        }
        let unit = loss_unit(state, &plan, p);
        handled.extend(unit.iter().copied());
        let mut options = loss_options(state, &unit);
        if options.is_empty() {
            losers.extend(unit);
        } else {
            let i = plan.loss_choice.get(&p).copied().unwrap_or(0);
            let i = if i < options.len() { i } else { 0 };
            replacement_moves.push(options.swap_remove(i));
        }
    }
    for &p in &losers {
        let reasons = plan.losses.get(&p).cloned().unwrap_or_default();
        let rule = match reasons.first() {
            Some(LossReason::ZeroLife) => "704.5a",
            Some(LossReason::DrewFromEmptyLibrary) => "704.5b",
            Some(LossReason::Poison) => "704.5c",
            Some(LossReason::TeamZeroLife) => "704.6a",
            Some(LossReason::TeamPoison) => "704.6b",
            Some(LossReason::CommanderDamage) => "704.6c",
            Some(LossReason::Emperor) => "809.5b",
            _ => "810.8a",
        };
        push(&mut out, rule, Event::PlayerLost { player: p, reasons });
    }

    // Counters (704.5q, 704.5r).
    for (id, kind, n, rule) in &plan.counters {
        if let Some(o) = obj_mut(state, *id) {
            let have = o.counters.entry(kind.clone()).or_insert(0);
            *have = have.saturating_sub(*n);
            if *have == 0 {
                o.counters.remove(kind);
            }
            push(
                &mut out,
                rule,
                Event::CountersRemoved {
                    object: *id,
                    counter: kind.clone(),
                    amount: *n,
                },
            );
        }
    }

    // Unattaching (704.5n, 704.5p, 702.103f).
    for (id, rule) in &plan.unattach {
        if let Some(o) = obj_mut(state, *id) {
            let lki = lki_of(*id).unwrap_or_else(|| Box::new(o.clone()));
            if let Some(from) = o.attached_to.take() {
                push(
                    &mut out,
                    rule,
                    Event::Unattached {
                        object: *id,
                        from,
                        lki,
                    },
                );
            }
            if o.bestowed {
                cease_to_be_bestowed(o);
                push(&mut out, rule, Event::CeasedToBeBestowed { object: *id });
            }
        }
    }

    // Sectors, protectors, speed.
    for (id, sector) in &plan.sectors {
        if let Some(o) = obj_mut(state, *id) {
            o.sector = Some(*sector);
            push(
                &mut out,
                "704.5u",
                Event::SectorChosen {
                    object: *id,
                    sector: *sector,
                },
            );
        }
    }
    for (id, p, rule) in &plan.protectors {
        if let Some(o) = obj_mut(state, *id) {
            o.protector = Some(*p);
            push(
                &mut out,
                rule,
                Event::ProtectorChosen {
                    battle: *id,
                    player: *p,
                },
            );
        }
    }
    for p in &plan.speed {
        if let Some(pl) = player_mut(state, *p) {
            pl.speed = Some(1);
            push(&mut out, "704.5aa", Event::SpeedBecameOne { player: *p });
        }
    }

    // Permanents leaving the battlefield (704.5f-k, m, s, v-z). Destruction (704.5g, 704.5h)
    // is replaced by regeneration unless another rule also puts it into the graveyard
    // (704.7: one shield replaces every destruction of it at once).
    for (id, removal) in &plan.removals {
        if regenerable(&before, *id, removal) {
            // The static ability (701.19b) is evaluated as things were before the check
            // (its source may be leaving at the same time); with a shield too, as chosen.
            let by_static = obj(&before, *id).and_then(|o| static_regeneration(&before, o));
            if let Some(o) = obj_mut(state, *id) {
                let use_static = by_static.is_some()
                    && (o.regeneration_shields == 0
                        || plan.regen_static.get(id).copied().unwrap_or(true));
                if use_static || o.regeneration_shields > 0 {
                    if !use_static {
                        o.regeneration_shields -= 1;
                    }
                    o.damage = 0;
                    o.deathtouch_damage = false;
                    o.tapped = true;
                    o.combat = CombatStatus::default();
                    push(
                        &mut out,
                        &removal.rules.join("+"),
                        Event::Regenerated {
                            object: *id,
                            by_static: by_static.filter(|_| use_static),
                        },
                    );
                    continue;
                }
            }
        }
        if let Some(mut e) = move_object(state, *id, Zone::Graveyard, removal.sacrifice) {
            if let (Event::ZoneChange { lki, .. }, Some(old)) = (&mut e, lki_of(*id)) {
                *lki = old;
            }
            push(&mut out, &removal.rules.join("+"), e);
        }
    }

    // Tokens and copies cease to exist (704.5d, 704.5e).
    for (id, rule) in &plan.cease {
        state.objects.retain(|o| o.id != *id);
        push(&mut out, rule, Event::CeasedToExist { object: *id });
    }

    // Dungeons (704.5t).
    for id in &plan.dungeons {
        state.objects.retain(|o| o.id != *id);
        push(&mut out, "704.5t", Event::DungeonRemoved { object: *id });
    }

    // Commanders (704.6d), schemes (704.6e), phenomena (704.6f).
    for id in &plan.commanders {
        if let Some(e) = move_object(state, *id, Zone::Command, false) {
            push(&mut out, "704.6d", e);
        }
    }
    for id in &plan.schemes {
        if let Some(e) = move_object(state, *id, Zone::SchemeDeck, false) {
            let new_id = match &e {
                Event::ZoneChange { new_id, .. } => *new_id,
                _ => *id,
            };
            push(&mut out, "704.6e", e);
            push(&mut out, "704.6e", Event::SchemeSetAside { object: new_id });
        }
    }
    for (p, id) in &plan.planeswalks {
        if let Some(e) = move_object(state, *id, Zone::PlanarDeck, false) {
            push(&mut out, "704.6f", e);
            push(
                &mut out,
                "704.6f",
                Event::Planeswalked {
                    player: *p,
                    phenomenon: *id,
                },
            );
        }
    }

    // Loss replacements, after the other moves of this check: objects this check already
    // moved stay where it put them (reading 31).
    for (p, which, instructions) in replacement_moves {
        let (source, effect) = match which {
            LossReplacementRef::Static { source } => (Some(source), None),
            LossReplacementRef::Effect { player: q, index } => {
                // One-shot: used up (CR 614; "the next time you would lose the game").
                if let Some(pl) = player_mut(state, q) {
                    if index < pl.loss_replacements.len() {
                        pl.loss_replacements.remove(index);
                    }
                }
                (None, Some(index))
            }
        };
        push(
            &mut out,
            "704.7",
            Event::LossReplaced {
                player: p,
                by: source.unwrap_or(0),
                effect,
            },
        );
        for ins in instructions {
            perform_loss_instruction(state, p, source, &ins, &mut out);
        }
    }

    // 701.3d: what was attached to the objects this check moved has become unattached.
    out.extend(detach_orphans(state, Some(&before)));
    (out, losers)
}
