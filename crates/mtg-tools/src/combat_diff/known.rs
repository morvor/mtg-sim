//! Disagreements a registered reading of the engine (docs/interpretations/combat.md) or a
//! named harness limitation explains. Each is recognized by its exact shape, so that a new
//! disagreement of another shape on the same board still counts as unexplained.

use super::Mismatch;
use mtg_combat_ref::{Ability, Combat, ObjectId, State, Target};
use serde_json::Value as J;

/// The register id (or harness limitation) explaining the disagreement, if any.
pub fn reading(rec: &J, state: &State, m: &Mismatch) -> Option<&'static str> {
    if banding_trample(rec, state, m) {
        return Some("banding-assigner-may-trample-over");
    }
    if banded_damage_for_trample(rec, state, m) {
        return Some("banded-attackers-damage-counts-for-trample");
    }
    None
}

/// `banded-attackers-damage-counts-for-trample` (provisional): the engine counts the damage
/// the defending player assigns for an attacker blocked by a creature with banding (702.22j)
/// toward a trampler's lethal damage (702.19b); the reference assigns it in the defending
/// player's announcement, after the attacking player's, and doesn't count it (its reading
/// 6). Shape: the reference rejects the engine's assignment because a trampler assigns
/// beyond a blocker that isn't assigned lethal damage, and counting the damage the engine
/// assigned to that blocker from attackers a banding blocker blocks makes it lethal (by
/// amount, or one of them has deathtouch), while without that damage it isn't.
fn banded_damage_for_trample(rec: &J, state: &State, m: &Mismatch) -> bool {
    if rec["kind"] != "damage" || m.field != "damage assignment" {
        return false;
    }
    // "source S assigns damage beyond its blockers but blocker B isn't assigned lethal
    // damage (702.19b)"
    let d = &m.detail;
    let num_after = |key: &str| -> Option<ObjectId> {
        let i = d.find(key)?;
        d[i + key.len()..].split_whitespace().next()?.parse().ok()
    };
    let (Some(src), Some(blocker)) = (num_after("source "), num_after("but blocker ")) else {
        return false;
    };
    if !d.contains("assigns damage beyond its blockers") {
        return false;
    }
    let Ok(combat) = serde_json::from_value::<Combat>(rec["combat"].clone()) else {
        return false;
    };
    if combat.attacker(src).is_none() || !combat.blockers_of(src).contains(&blocker) {
        return false;
    }
    let banded = |a: ObjectId| {
        combat.blockers_of(a).iter().any(|b| {
            state.permanent(*b).is_some_and(|x| {
                x.has(|ab| matches!(ab, Ability::Banding | Ability::BandsWithOther(_)))
            })
        })
    };
    let to_blocker: Vec<(ObjectId, u32)> = rec["assigned"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| {
            let s = x[0].as_u64()? as ObjectId;
            let t: Target = serde_json::from_value(x[1].clone()).ok()?;
            let n = x[2].as_u64()? as u32;
            (t == Target::Permanent(blocker) && n > 0 && combat.attacker(s).is_some())
                .then_some((s, n))
        })
        .collect();
    let Some(b) = state.permanent(blocker) else {
        return false;
    };
    let lethal = |with_banded: bool| {
        let counted: Vec<&(ObjectId, u32)> = to_blocker
            .iter()
            .filter(|(s, _)| with_banded || *s == src || !banded(*s))
            .collect();
        let deathtouch = counted
            .iter()
            .any(|(s, _)| state.permanent(*s).is_some_and(|x| x.deathtouch()));
        let total: i64 = counted.iter().map(|(_, n)| *n as i64).sum();
        deathtouch || total >= (b.toughness - b.damage).max(0)
    };
    to_blocker.iter().any(|(s, _)| *s != src && banded(*s)) && lethal(true) && !lethal(false)
}

/// `banding-assigner-may-trample-over` (provisional): when banding makes the defending
/// player assign a blocked trampler's damage (702.22j), the engine lets them assign the
/// excess beyond lethal damage to the player, planeswalker or battle it attacks (trample,
/// 702.19b); the reference's reading 7 keeps it among the blockers. Shape: a damage
/// assignment the reference rejects for a recipient that is the source's attack target (or
/// the attacked planeswalker's controller), or engine-offered recipients that add only
/// those, for a trampler blocked by a creature with banding or "bands with other".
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

    /// A trampler (10) and a deathtouch creature (11) attack; 20 blocks both, a banding
    /// creature (21) blocks 11, so the defending player assigns 11's damage (702.22j). The
    /// engine counts 11's deathtouch damage to 20 for 10's trample
    /// (`banded-attackers-damage-counts-for-trample`); the reference doesn't. Explained only
    /// when that damage is what makes 20's damage lethal.
    #[test]
    fn banded_attackers_damage_for_trample_needs_the_banded_damage_to_make_it_lethal() {
        let rec = |from_banded: u64, from_trampler: u64, deathtouch: bool| {
            let mut rats = json!({"id": 11, "controller": 1, "types": ["creature"], "power": 1,
                                  "toughness": 1, "abilities": []});
            if deathtouch {
                rats["abilities"] = json!(["deathtouch"]);
            }
            json!({
                "kind": "damage",
                "state": {
                    "active_player": 1,
                    "players": [{"id": 1, "life": 20}, {"id": 2, "life": 20}],
                    "permanents": [
                        {"id": 10, "controller": 1, "types": ["creature"], "power": 6,
                         "toughness": 6, "abilities": ["trample"]},
                        rats,
                        {"id": 20, "controller": 2, "types": ["creature"], "power": 0,
                         "toughness": 4, "abilities": ["can_block_any_number"]},
                        {"id": 21, "controller": 2, "types": ["creature"], "power": 0,
                         "toughness": 1, "abilities": ["banding"]},
                    ],
                },
                "combat": {"attackers": [{"id": 10, "target": {"player": 2}},
                                         {"id": 11, "target": {"player": 2}}],
                           "blockers": [{"id": 20, "blocking": [10, 11]},
                                        {"id": 21, "blocking": [11]}]},
                "step": "only",
                "engine_deals": [10, 11, 20, 21],
                "assigned": [[11, {"permanent": 20}, from_banded],
                             [11, {"permanent": 21}, 1 - from_banded],
                             [10, {"permanent": 20}, from_trampler],
                             [10, {"player": 2}, 6 - from_trampler]],
                "offers": [],
            })
        };
        // Deathtouch damage from the banded attacker: lethal only with it. Explained.
        assert_eq!(
            outcome(rec(1, 0, true)),
            (vec![], vec!["banded-attackers-damage-counts-for-trample"])
        );
        // Without deathtouch, 1 + 0 isn't lethal for a toughness of 4 either way.
        assert_eq!(
            outcome(rec(1, 0, false)),
            (vec!["damage assignment".to_string()], vec![])
        );
        // No damage from the banded attacker to the shared blocker: not this reading.
        assert_eq!(
            outcome(rec(0, 2, true)),
            (vec!["damage assignment".to_string()], vec![])
        );
    }
}
