//! The JSON input format: a state written in JSON parses, evaluates, and round-trips.

use mtg_combat_ref::*;
use mtg_data::cr;

/// The example from the README.
const EXAMPLE: &str = r#"{
  "active_player": 1,
  "players": [{"id": 1, "life": 20}, {"id": 2, "life": 20}],
  "permanents": [
    {"id": 10, "controller": 1, "types": ["creature"], "colors": ["green"],
     "power": 5, "toughness": 5, "abilities": ["trample", "deathtouch"]},
    {"id": 11, "controller": 1, "types": ["creature"], "power": 2, "toughness": 2,
     "abilities": [{"landwalk": {"subtype": "Island"}}]},
    {"id": 20, "controller": 2, "types": ["creature"], "power": 2, "toughness": 3},
    {"id": 21, "controller": 2, "types": ["creature"], "power": 1, "toughness": 1,
     "abilities": [{"can_block_only": {"has": "flying"}}]},
    {"id": 30, "controller": 2, "types": ["land"], "subtypes": ["Island"],
     "supertypes": ["Basic"]},
    {"id": 40, "controller": 2, "types": ["planeswalker"], "loyalty": 3}
  ],
  "effects": [{"attack_cost": {"player": 2, "amount": 2}}]
}"#;

#[test]
fn json_state_parses_and_evaluates() {
    cr!("508.1", "509.1", "510.1", "702.19b", "702.2c", "702.14c");
    let state = State::from_json(EXAMPLE).expect("parses");
    // Round trip.
    let again: State = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
    assert_eq!(again, state);

    let attack: AttackDeclaration = serde_json::from_str(
        r#"{"attackers": [{"creature": 10, "target": {"player": 2}},
                          {"creature": 11, "target": {"permanent": 40}}],
            "max_payable": 2}"#,
    )
    .unwrap();
    let chk = check_attackers(&state, &attack).unwrap();
    assert!(chk.legal, "{:?}", chk.violations);
    assert_eq!(chk.total_cost, 2);
    let mut combat = Combat::from_attack(&state, &attack).unwrap();

    // The islandwalker can't be blocked; 21 can block only flyers.
    let bad: BlockDeclaration =
        serde_json::from_str(r#"{"blockers": [{"creature": 20, "attackers": [11]}]}"#).unwrap();
    let chk = check_blockers(&state, &combat, &bad).unwrap();
    let json = serde_json::to_value(&chk.violations).unwrap();
    assert_eq!(
        json,
        serde_json::json!([{"violation": "landwalk", "attacker": 11, "blocker": 20, "land": 30}])
    );
    let block: BlockDeclaration =
        serde_json::from_str(r#"{"blockers": [{"creature": 20, "attackers": [10]}]}"#).unwrap();
    assert!(check_blockers(&state, &combat, &block).unwrap().legal);
    combat.add_blocks(&state, &block).unwrap();

    // The combat also round-trips through JSON.
    let cj = serde_json::to_string(&combat).unwrap();
    let combat2: Combat = serde_json::from_str(&cj).unwrap();
    assert_eq!(combat2, combat);

    // Deathtouch + trample: 1 to the blocker, 4 to the player; 2 to the planeswalker.
    let r = damage_step(&state, &combat2, DamageStep::Only, &mut FirstLegal).unwrap();
    let rj = serde_json::to_value(&r).unwrap();
    let back: StepResult = serde_json::from_value(rj).unwrap();
    assert_eq!(back, r);
    let after = apply_step(&state, &r);
    assert_eq!(after.player(2).unwrap().life, 16);
    assert_eq!(after.permanent(40).unwrap().loyalty, 1);
    assert_eq!(after.permanent(20).unwrap().damage, 1);
    assert!(after.permanent(20).unwrap().deathtouch_damage);
    assert_eq!(after.permanent(10).unwrap().damage, 2);

    // A scripted answer written in JSON.
    let answer: Answer = serde_json::from_str(
        r#"{"assign_combat_damage": {"sources": [
              {"source": 10, "damage": [{"to": {"permanent": 20}, "amount": 5}]},
              {"source": 11, "damage": [{"to": {"permanent": 40}, "amount": 2}]}]}}"#,
    )
    .unwrap();
    let mut p = Scripted::new([answer]);
    p.fallback_to_first_legal = true;
    let r = damage_step(&state, &combat2, DamageStep::Only, &mut p).unwrap();
    assert_eq!(
        r.events
            .iter()
            .filter(|e| e.to == Target::Permanent(20))
            .map(|e| e.amount)
            .sum::<u32>(),
        5
    );
}

#[test]
fn unknown_fields_are_rejected() {
    cr!("508.1");
    let bad = r#"{"active_player": 1, "players": [{"id": 1, "lief": 20}]}"#;
    assert!(State::from_json(bad).is_err());
    let bad = r#"{"active_player": 1, "players": [{"id": 1}],
                  "permanents": [{"id": 1, "controller": 1, "abilities": ["flyng"]}]}"#;
    assert!(State::from_json(bad).is_err());
}

#[test]
fn readme_combat_and_answer_json_parse() {
    cr!("506.4c", "509.1h");
    let combat: Combat = serde_json::from_str(
        r#"{"attackers": [{"id": 10, "target": {"player": 2}, "blocked": true},
               {"id": 11, "target": null, "original_target": {"permanent": 40},
                "attacked_planeswalker": true, "defending_player": 2}],
            "blockers": [{"id": 20, "blocking": [10]}],
            "bands": []}"#,
    )
    .unwrap();
    assert!(combat.is_blocked(10));
    assert_eq!(combat.attacker(11).unwrap().target, None);
    let answer: Answer = serde_json::from_str(
        r#"{"assign_combat_damage": {"sources": [
  {"source": 10, "damage": [{"to": {"permanent": 20}, "amount": 1},
                            {"to": {"player": 2}, "amount": 4}]},
  {"source": 30, "as_though_unblocked": true, "damage": [{"to": {"player": 2}, "amount": 7}]}]}}"#,
    )
    .unwrap();
    let Answer::AssignCombatDamage(a) = answer;
    assert!(a.sources[1].as_though_unblocked);
    let block: BlockDeclaration = serde_json::from_str(
        r#"{"player": 2, "blockers": [{"creature": 20, "attackers": [10]}], "max_payable": 0}"#,
    )
    .unwrap();
    assert_eq!(block.player, Some(2));
}
