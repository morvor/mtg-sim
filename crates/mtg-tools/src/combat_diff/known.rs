//! Disagreements a registered reading of the engine (docs/interpretations/combat.md) or a
//! named harness limitation explains. Each is recognized by its exact shape, so that a new
//! disagreement of another shape on the same board still counts as unexplained.

use super::Mismatch;
use mtg_combat_ref::{
    check_attackers, validate, Ability, AssignmentRequest, AttackDeclaration, CardType, Combat,
    DamageStep, Effect, Filter, ObjectId, OverPlaneswalker, Role, SourceAssignment, State, Target,
    Targets,
};
use serde_json::Value as J;

/// The register id (or harness limitation) explaining the disagreement, if any.
pub fn reading(rec: &J, state: &State, m: &Mismatch) -> Option<&'static str> {
    if banding_trample(rec, state, m) {
        return Some("banding-assigner-may-trample-over");
    }
    if conditional_requirements_in_force(state, m) {
        return Some("conditional-attack-requirements-in-force");
    }
    None
}

/// `conditional-attack-requirements-in-force` (provisional): the engine judges a
/// declaration by the conditional requirements ("if a creature you control attacks, this
/// creature also attacks if able") it brings into force, like any other requirement but
/// after the unconditional ones; the reference counts one as disobeyed only if its creature
/// could have been added to the declaration (its reading 24). So the engine refuses some
/// declarations the reference accepts, never the other way around. Shape: a declaration the
/// engine refuses and the reference accepts, but refuses too once the reading is written
/// into the state (`judged_by_those_in_force`).
fn conditional_requirements_in_force(state: &State, m: &Mismatch) -> bool {
    if m.field != "random attack legality" || m.engine != J::Bool(false) {
        return false;
    }
    // "declaration {...} violations [...] (obeyed N, max N)"
    let decl = m
        .detail
        .strip_prefix("declaration ")
        .and_then(|d| d.split_once(" violations "))
        .and_then(|(d, _)| serde_json::from_str::<AttackDeclaration>(d).ok());
    let Some(decl) = decl else {
        return false;
    };
    judged_by_those_in_force(state, &decl)
        .is_some_and(|s| check_attackers(&s, &decl).is_ok_and(|c| !c.legal))
}

/// `state` with the requirements `decl` is judged by under
/// `conditional-attack-requirements-in-force` as plain ones the reference counts: "this
/// creature attacks if able" for each conditional one whose condition `decl` meets (by any
/// attacker, itself included), none for the others, and each unconditional one as many
/// times over as makes it count for more than all of those together. None if no
/// conditional one is in force: the readings then agree.
fn judged_by_those_in_force(state: &State, decl: &AttackDeclaration) -> Option<State> {
    let met = |f: &Filter| {
        let mut attackers = decl.attackers.iter();
        attackers.any(|a| state.permanent(a.creature).is_some_and(|p| f.matches(p)))
    };
    let attacking = state.attacking_players();
    let in_force: Vec<usize> = state
        .permanents
        .iter()
        .map(|p| {
            if !p.is_creature() || !attacking.contains(&p.controller) {
                return 0;
            }
            let own = p
                .abilities
                .iter()
                .filter(|a| matches!(a, Ability::AttacksIfAnotherAttacks(f) if met(f)));
            let given = state.effects.iter().filter(|e| {
                matches!(e, Effect::AttackRequirementIf { creatures, if_attacks }
                    if creatures.matches(p) && met(if_attacks))
            });
            own.count() + given.count()
        })
        .collect();
    let times = in_force.iter().sum::<usize>() + 1;
    if times == 1 {
        return None;
    }
    let mut s = state.clone();
    for (p, n) in s.permanents.iter_mut().zip(in_force) {
        let mut abilities = Vec::new();
        for a in std::mem::take(&mut p.abilities) {
            let copies = match a {
                Ability::AttacksIfAnotherAttacks(_) => 0,
                Ability::AttacksEachCombatIfAble | Ability::AttacksIfAble(_) => times,
                _ => 1,
            };
            abilities.extend(std::iter::repeat_n(a, copies));
        }
        // Goad's two requirements for each player (CR 701.15b-d).
        let mut goaders = std::mem::take(&mut p.goaded_by);
        goaders.sort();
        goaders.dedup();
        for g in goaders {
            for _ in 0..times {
                abilities.push(Ability::AttacksEachCombatIfAble);
                abilities.push(Ability::AttacksIfAble(Targets::PlayerOtherThan(vec![g])));
            }
        }
        abilities.extend(std::iter::repeat_n(Ability::AttacksEachCombatIfAble, n));
        p.abilities = abilities;
    }
    let mut effects = Vec::new();
    for e in std::mem::take(&mut s.effects) {
        let copies = match e {
            Effect::AttackRequirementIf { .. } => 0,
            Effect::AttackRequirement { .. } | Effect::PlayerMustAttack { .. } => times,
            _ => 1,
        };
        effects.extend(std::iter::repeat_n(e, copies));
    }
    s.effects = effects;
    Some(s)
}

/// Whether the reference accepts the engine's answer to every announcement of the step
/// (`validate`, 510.1e) once `reading` has adjusted each request (its `prior` the damage of
/// the earlier announcements, as the reference counts it). A disagreement a
/// reading explains must leave nothing else wrong: the reference stops at the first part of
/// an announcement it rejects, so the rest of the step is checked here with the reading
/// applied.
fn step_legal_under(
    rec: &J,
    state: &State,
    combat: &Combat,
    reading: impl Fn(&State, &Combat, &mut AssignmentRequest),
) -> bool {
    let Ok(step) = serde_json::from_value::<DamageStep>(rec["step"].clone()) else {
        return false;
    };
    let engine = super::by_pair(&rec["assigned"]);
    let Ok((requests, answers, _)) = super::engine_answers(state, combat, &step, &engine) else {
        return false;
    };
    let mut earlier: Vec<SourceAssignment> = Vec::new();
    for (req, answer) in requests.iter().zip(&answers) {
        let mut r = req.clone();
        r.prior = earlier.clone();
        reading(state, combat, &mut r);
        match validate(state, &r, answer) {
            Ok(full) => earlier.extend(full.sources),
            Err(_) => return false,
        }
    }
    true
}

/// `banding-assigner-may-trample-over` applied to a request: an attacking creature with
/// trample that a creature with banding blocks may assign damage beyond its blockers to
/// what it attacks (and with trample over planeswalkers, beyond an attacked planeswalker's
/// loyalty, to its controller), as when its controller assigns it (702.19b-c).
fn keep_trample_under_banding(state: &State, combat: &Combat, r: &mut AssignmentRequest) {
    for o in r.sources.iter_mut() {
        if o.role != Role::Attacker {
            continue;
        }
        let Some(p) = state.permanent(o.source) else {
            continue;
        };
        let top = p.has_ability(&Ability::TrampleOverPlaneswalkers);
        if !(top || p.has_ability(&Ability::Trample)) {
            continue;
        }
        let banded = combat.blockers_of(o.source).iter().any(|b| {
            state.permanent(*b).is_some_and(|x| {
                x.has(|ab| matches!(ab, Ability::Banding | Ability::BandsWithOther(_)))
            })
        });
        if !banded {
            continue;
        }
        let Some(t) = combat.attacker(o.source).and_then(|a| a.target) else {
            continue;
        };
        let in_game = |t: &Target| match t {
            Target::Player(pl) => state.player(*pl).is_some(),
            Target::Permanent(_) => true,
        };
        if in_game(&t) && !o.recipients.contains(&t) {
            o.recipients.push(t);
        }
        if let (true, Target::Permanent(pw)) = (top, t) {
            if let Some(x) = state.permanent(pw).filter(|x| x.is(CardType::Planeswalker)) {
                let c = Target::Player(x.controller);
                if in_game(&c) && !o.recipients.contains(&c) {
                    o.recipients.push(c);
                }
                o.over_planeswalker = Some(OverPlaneswalker {
                    planeswalker: pw,
                    loyalty: x.loyalty,
                    controller: x.controller,
                });
            }
        }
    }
}

/// `banding-assigner-may-trample-over`: when banding makes the defending
/// player assign a blocked trampler's damage (702.22j), the engine lets them assign the
/// excess beyond lethal damage to the player, planeswalker or battle it attacks (trample,
/// 702.19b); the reference's reading 7 keeps it among the blockers. Shape: a damage
/// assignment the reference rejects for a recipient that is the source's attack target (or
/// the attacked planeswalker's controller), or engine-offered recipients that add only
/// those, for a trampler blocked by a creature with banding or "bands with other"; for an
/// assignment, with the reading applied (`keep_trample_under_banding`) the reference must
/// also accept every announcement of the step (`step_legal_under`).
fn banding_trample(rec: &J, state: &State, m: &Mismatch) -> bool {
    if rec["kind"] != "damage" {
        return false;
    }
    let Ok(combat) = serde_json::from_value::<Combat>(rec["combat"].clone()) else {
        return false;
    };
    let qualifies = |src: ObjectId, to: &[Target]| -> bool {
        let Some(p) = state.permanent(src) else {
            return false;
        };
        if !(p.has_ability(&Ability::Trample) || p.has_ability(&Ability::TrampleOverPlaneswalkers))
        {
            return false;
        }
        let Some(a) = combat.attacker(src) else {
            return false;
        };
        let banded = combat.blockers_of(src).iter().any(|b| {
            state.permanent(*b).is_some_and(|x| {
                x.has(|ab| matches!(ab, Ability::Banding | Ability::BandsWithOther(_)))
            })
        });
        let mut beyond: Vec<Target> = a.target.into_iter().collect();
        if let Some(Target::Permanent(pw)) = a.target {
            if let Some(x) = state.permanent(pw) {
                beyond.push(Target::Player(x.controller));
            }
        }
        banded && !to.is_empty() && to.iter().all(|t| beyond.contains(t))
    };
    match m.field.as_str() {
        "damage assignment" => {
            // "source N can't assign damage to X (510.1b-d, 702.19)"
            let d = &m.detail;
            let Some(i) = d.find("source ") else {
                return false;
            };
            let rest = &d[i + 7..];
            let src: Option<ObjectId> = rest.split_whitespace().next().and_then(|x| x.parse().ok());
            let Some(j) = rest.find("can't assign damage to ") else {
                return false;
            };
            let t = &rest[j + "can't assign damage to ".len()..];
            let to = if let Some(x) = t.strip_prefix("Player(") {
                x.split(')')
                    .next()
                    .and_then(|n| n.parse().ok())
                    .map(Target::Player)
            } else if let Some(x) = t.strip_prefix("Permanent(") {
                x.split(')')
                    .next()
                    .and_then(|n| n.parse().ok())
                    .map(Target::Permanent)
            } else {
                None
            };
            // The reading lets the defending player assign the excess: what the attacker's
            // trample needs before any damage goes beyond its blockers still holds.
            matches!((src, to), (Some(s), Some(to)) if qualifies(s, &[to])
                && src.is_some_and(|s| trample_lethal_first(rec, state, &combat, s)))
                && step_legal_under(rec, state, &combat, keep_trample_under_banding)
        }
        "damage recipients offered" => {
            let src: Option<ObjectId> = m
                .detail
                .strip_prefix("creature ")
                .and_then(|x| x.parse().ok());
            let e: Vec<Target> = serde_json::from_value(m.engine.clone()).unwrap_or_default();
            let r: Vec<Target> = serde_json::from_value(m.reference.clone()).unwrap_or_default();
            let extra: Vec<Target> = e.iter().filter(|t| !r.contains(t)).copied().collect();
            let missing = r.iter().any(|t| !e.contains(t));
            !missing && matches!(src, Some(s) if qualifies(s, &extra))
        }
        _ => false,
    }
}

/// Whether the damage `src` assigned in a damage record goes beyond the creatures blocking
/// it only once each of them is assigned lethal damage (702.19b: counting damage already
/// marked and the damage other sources assign it in the step; any amount from a source
/// with deathtouch, 702.2c), and to an attacked planeswalker's controller only once the
/// planeswalker is assigned damage at least equal to its loyalty (702.19c).
fn trample_lethal_first(rec: &J, state: &State, combat: &Combat, src: ObjectId) -> bool {
    let assigned: Vec<(ObjectId, Target, u32)> = rec["assigned"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| {
            let s = x[0].as_u64()? as ObjectId;
            let t: Target = serde_json::from_value(x[1].clone()).ok()?;
            Some((s, t, x[2].as_u64()? as u32))
        })
        .filter(|(_, _, n)| *n > 0)
        .collect();
    let blockers: Vec<ObjectId> = combat
        .blockers_of(src)
        .into_iter()
        .filter(|b| state.permanent(*b).is_some_and(|p| p.is_creature()))
        .collect();
    let to = |t: Target| -> i64 {
        assigned
            .iter()
            .filter(|(_, x, _)| *x == t)
            .map(|(_, _, n)| *n as i64)
            .sum()
    };
    let beyond = assigned
        .iter()
        .any(|(s, t, _)| *s == src && !blockers.iter().any(|b| *t == Target::Permanent(*b)));
    if !beyond {
        return true;
    }
    let lethal = blockers.iter().all(|b| {
        let Some(p) = state.permanent(*b) else {
            return false;
        };
        let deathtouch = assigned.iter().any(|(s, t, _)| {
            *t == Target::Permanent(*b) && state.permanent(*s).is_some_and(|x| x.deathtouch())
        });
        deathtouch || to(Target::Permanent(*b)) >= (p.toughness - p.damage).max(0)
    });
    let planeswalker = match combat.attacker(src).and_then(|a| a.target) {
        Some(Target::Permanent(pw)) => state.permanent(pw).is_none_or(|x| {
            let to_controller = assigned
                .iter()
                .any(|(s, t, _)| *s == src && *t == Target::Player(x.controller));
            !to_controller || to(Target::Permanent(pw)) >= x.loyalty.max(0)
        }),
        _ => true,
    };
    lethal && planeswalker
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    /// The disagreements of a record and the readings explaining them, as `compare` finds
    /// them: (unexplained fields, explaining readings).
    fn outcome(rec: serde_json::Value) -> (Vec<String>, Vec<&'static str>) {
        match super::super::compare(&rec) {
            Ok(o) => (
                o.mismatches.iter().map(|m| m.field.clone()).collect(),
                o.known.iter().map(|(_, r)| *r).collect(),
            ),
            Err(_) => panic!("the record must be comparable"),
        }
    }

    fn attack_record(
        permanents: serde_json::Value,
        effects: serde_json::Value,
    ) -> serde_json::Value {
        json!({
            "kind": "attack",
            "state": {
                "active_player": 1,
                "players": [{"id": 1}, {"id": 2}],
                "permanents": permanents,
                "effects": effects,
            },
            "declared": {"attackers": []},
            "random": [],
        })
    }

    /// The engine's verdict on a declaration of creatures attacking player 2, compared.
    fn verdict(
        permanents: serde_json::Value,
        effects: serde_json::Value,
        attackers: &[u32],
        engine_legal: bool,
    ) -> (Vec<String>, Vec<&'static str>) {
        let mut rec = attack_record(permanents, effects);
        rec["declared"] = serde_json::Value::Null;
        let decl: Vec<_> = attackers
            .iter()
            .map(|a| json!({"creature": a, "target": {"player": 2}}))
            .collect();
        rec["random"] = json!([{"decl": {"attackers": decl}, "engine_legal": engine_legal}]);
        outcome(rec)
    }

    /// Crawlspace, a creature that must attack (10), one that must attack if another does
    /// (11) and one nothing requires to attack (12): the engine refuses 10 and 12, since 10
    /// and 11 obey more (`conditional-attack-requirements-in-force`); the reference accepts
    /// them, since 11 couldn't be added. Refusing the declaration the reading asks for, or
    /// accepting one both refuse, isn't that reading.
    #[test]
    fn conditional_requirements_in_force_explain_only_what_the_reading_refuses() {
        let known = (vec![], vec!["conditional-attack-requirements-in-force"]);
        let unexplained = (vec!["random attack legality".to_string()], vec![]);
        let agreed = (vec![], vec![]);
        let creature = |id: u32, abilities: serde_json::Value| json!({"id": id, "controller": 1, "types": ["creature"], "abilities": abilities});
        let must = json!(["attacks_each_combat_if_able"]);
        let if_any = |ids: &[u32]| json!([{"attacks_if_another_attacks": {"ids": ids}}]);
        let board = json!([
            creature(10, must),
            creature(11, if_any(&[10, 11, 12])),
            creature(12, json!([]))
        ]);
        let two = json!([{"max_attackers_against": {"player": 2, "max": 2}}]);
        let on_board = |a: &[u32], legal| verdict(board.clone(), two.clone(), a, legal);
        assert_eq!(on_board(&[10, 12], false), known);
        assert_eq!(on_board(&[10, 11], true), agreed);
        assert_eq!(on_board(&[10, 11], false), unexplained);
        assert_eq!(on_board(&[11, 12], true), unexplained);
        // Goaded instead, by a third player.
        let mut goaded = board.clone();
        goaded[0] = json!({"id": 10, "controller": 1, "types": ["creature"], "goaded_by": [3]});
        assert_eq!(verdict(goaded, two, &[10, 12], false), known);
        // War's Toll on two creatures with Silent Arbiter: either may attack alone, its own
        // attack being required too.
        let toll = json!([
            creature(10, if_any(&[10, 11])),
            creature(11, if_any(&[10, 11]))
        ]);
        let one = json!([{"max_attackers": 1}]);
        assert_eq!(verdict(toll.clone(), one.clone(), &[10], true), agreed);
        assert_eq!(verdict(toll, one, &[10], false), unexplained);
    }

    /// A creature that must attack, with a cost of zero to attack: the engine lets it stay
    /// home (`combat-tax-of-zero-is-a-cost`, decided), and since nversion-combat-3 the
    /// reference agrees (its reading 26): no disagreement left to explain.
    #[test]
    fn a_creatures_own_zero_cost_excuses_not_attacking() {
        let rec = attack_record(
            json!([{"id": 10, "controller": 1, "types": ["creature"],
                    "abilities": ["attacks_each_combat_if_able", {"attack_cost": 0}]}]),
            json!([]),
        );
        assert_eq!(outcome(rec), (vec![], vec![]));
    }

    /// A tax of zero on attacking the player: staying home is legal (both agree), but with a
    /// planeswalker the creature could attack for free, staying home isn't.
    #[test]
    fn a_zero_tax_on_a_player_doesnt_excuse_a_free_attack_elsewhere() {
        let creature = json!({"id": 10, "controller": 1, "types": ["creature"],
                              "abilities": ["attacks_each_combat_if_able"]});
        let tax = json!([{"attack_cost": {"player": 2, "amount": 0}}]);
        let alone = attack_record(json!([creature.clone()]), tax.clone());
        assert_eq!(outcome(alone), (vec![], vec![]));
        let with_pw = attack_record(
            json!([creature, {"id": 40, "controller": 2, "types": ["planeswalker"], "loyalty": 3}]),
            tax,
        );
        assert_eq!(
            outcome(with_pw),
            (vec!["declared attack".to_string()], vec![])
        );
    }

    /// A blocker whose real cost to block is paid blocks another attacker than the Lure
    /// creature it could block for that cost (the engine's behavior before
    /// `block-requirements-once-a-cost-is-paid`): a disagreement, which no zero cost of
    /// another creature excuses.
    #[test]
    fn a_paid_block_ignoring_lure_is_a_disagreement() {
        let rec = json!({
            "kind": "block",
            "state": {
                "active_player": 1,
                "players": [{"id": 1}, {"id": 2}],
                "permanents": [
                    {"id": 10, "controller": 1, "types": ["creature"], "abilities": ["all_able_must_block"]},
                    {"id": 11, "controller": 1, "types": ["creature"]},
                    {"id": 20, "controller": 2, "types": ["creature"], "abilities": [{"block_cost": 1}]},
                    {"id": 21, "controller": 2, "types": ["creature"], "abilities": [{"block_cost": 0}]},
                ],
            },
            "combat": {"attackers": [{"id": 10, "target": {"player": 2}},
                                     {"id": 11, "target": {"player": 2}}],
                       "blockers": []},
            "declared": {"player": 2, "blockers": [{"creature": 20, "attackers": [11]}]},
            "random": [],
        });
        assert_eq!(outcome(rec), (vec!["declared block".to_string()], vec![]));
    }

    /// A trampler blocked by a creature with banding: the defending player assigns its
    /// damage and, under `banding-assigner-may-trample-over`, may send the excess to
    /// themselves once the blocker is assigned lethal damage. Damage to the player without
    /// lethal damage to the blocker first isn't that reading.
    #[test]
    fn banding_trample_reading_needs_lethal_damage_to_the_blockers_first() {
        let rec = |to_blocker: u64, to_player: u64| {
            json!({
                "kind": "damage",
                "state": {
                    "active_player": 1,
                    "players": [{"id": 1, "life": 20}, {"id": 2, "life": 20}],
                    "permanents": [
                        {"id": 10, "controller": 1, "types": ["creature"], "power": 4,
                         "toughness": 4, "abilities": ["trample"]},
                        {"id": 20, "controller": 2, "types": ["creature"], "power": 1,
                         "toughness": 2, "abilities": ["banding"]},
                    ],
                },
                "combat": {"attackers": [{"id": 10, "target": {"player": 2}}],
                           "blockers": [{"id": 20, "blocking": [10]}]},
                "step": "only",
                "engine_deals": [10, 20],
                "assigned": [[10, {"permanent": 20}, to_blocker], [10, {"player": 2}, to_player],
                             [20, {"permanent": 10}, 1]],
                "offers": [],
            })
        };
        assert_eq!(
            outcome(rec(2, 2)),
            (vec![], vec!["banding-assigner-may-trample-over"])
        );
        assert_eq!(
            outcome(rec(1, 3)),
            (vec!["damage assignment".to_string()], vec![])
        );
    }

    /// The banding trample reading explains the trampler's excess to the player, not
    /// anything else of the announcement the reference stopped checking at it: 10 (4/4
    /// trample) is blocked by 20 (banding) and 21, which also blocks 11; P2 assigns 10's
    /// damage (lethal to both blockers, 1 to P2) and 21's. With 21 assigning 3 damage for its
    /// power of 2 the record isn't explained.
    #[test]
    fn banding_trample_reading_doesnt_cover_the_rest_of_the_announcement() {
        let rec = |from_21_to_10: u64| {
            json!({
                "kind": "damage",
                "state": {
                    "active_player": 1,
                    "players": [{"id": 1, "life": 20}, {"id": 2, "life": 20}],
                    "permanents": [
                        {"id": 10, "controller": 1, "types": ["creature"], "power": 4,
                         "toughness": 4, "abilities": ["trample"]},
                        {"id": 11, "controller": 1, "types": ["creature"], "power": 1,
                         "toughness": 1},
                        {"id": 20, "controller": 2, "types": ["creature"], "power": 1,
                         "toughness": 2, "abilities": ["banding"]},
                        {"id": 21, "controller": 2, "types": ["creature"], "power": 2,
                         "toughness": 1, "abilities": [{"can_block_additional": 1}]},
                    ],
                },
                "combat": {"attackers": [{"id": 10, "target": {"player": 2}},
                                         {"id": 11, "target": {"player": 2}}],
                           "blockers": [{"id": 20, "blocking": [10]},
                                        {"id": 21, "blocking": [10, 11]}]},
                "step": "only",
                "engine_deals": [10, 11, 20, 21],
                "assigned": [[10, {"permanent": 20}, 2], [10, {"permanent": 21}, 1],
                             [10, {"player": 2}, 1], [11, {"permanent": 21}, 1],
                             [20, {"permanent": 10}, 1], [21, {"permanent": 10}, from_21_to_10],
                             [21, {"permanent": 11}, 1]],
                "offers": [],
            })
        };
        assert_eq!(
            outcome(rec(1)),
            (vec![], vec!["banding-assigner-may-trample-over"])
        );
        assert_eq!(
            outcome(rec(2)),
            (vec!["damage assignment".to_string()], vec![])
        );
    }
}
