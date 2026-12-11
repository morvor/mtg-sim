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
    let bad = r#"{"active_player": 1, "players": [{"id": 1, "lief": 20}]}"#;
    assert!(State::from_json(bad).is_err());
    let bad = r#"{"active_player": 1, "players": [{"id": 1}],
                  "permanents": [{"id": 1, "controller": 1, "abilities": ["flyng"]}]}"#;
    assert!(State::from_json(bad).is_err());
}

#[test]
fn readme_combat_and_answer_json_parse() {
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
    let Answer::AssignCombatDamage(a) = answer else {
        panic!("an assignment")
    };
    assert!(a.sources[1].as_though_unblocked);
    let block: BlockDeclaration = serde_json::from_str(
        r#"{"player": 2, "blockers": [{"creature": 20, "attackers": [10]}], "max_payable": 0}"#,
    )
    .unwrap();
    assert_eq!(block.player, Some(2));
}

/// The vocabulary added in nversion-combat-3, written as a harness would write it.
const VOCABULARY: &str = r#"{
  "active_player": 1,
  "players": [{"id": 1, "life": 20}, {"id": 2, "life": 20, "protection": [{"color": "black"}]},
              {"id": 3, "life": 20}],
  "permanents": [
    {"id": 10, "controller": 1, "types": ["creature"], "power": 3, "toughness": 3,
     "goaded_by": [2], "attacked_players_this_turn": [3], "sector": "alpha",
     "abilities": [{"attacks_if_able": {"player_other_than": [2]}},
                   "cant_attack_player_attacked_this_turn",
                   {"attack_cost": {"generic": 1, "colored": ["red"], "life": 2}},
                   {"must_be_blocked_by": {"filter": {"subtype": "Eldrazi"}}},
                   "may_assign_to_defending_players_creature"]},
    {"id": 11, "controller": 1, "types": ["creature"], "power": 2, "toughness": 2,
     "abilities": [{"attacks_if_another_attacks": "any"},
                   {"cant_attack_unless_others_attack": {"filter": {"color": "green"}}},
                   {"cant_attack_targets": {"not": "any_player"}},
                   {"attack_cost": 2}, "assigns_as_though_unblocked"]},
    {"id": 20, "controller": 2, "types": ["creature"], "power": 1, "toughness": 4,
     "abilities": [{"can_block_as_though_lacking": {"ability": "landwalk"}},
                   {"can_block_as_though_had": {"ability": "reach",
                                                "attackers": {"subtype": "Dragon"}}},
                   "can_block_as_though_untapped",
                   {"cant_block_unless_others_block": {"at_least": 2}},
                   {"block_cost": {"tap": [{"filter": {"type": "creature"}, "not_declared": true}]}},
                   {"block_cost_against": {"attackers": {"power_at_least": 3}, "cost": 1}},
                   {"blockers_pay": {"phyrexian": ["white"]}}]},
    {"id": 40, "controller": 3, "types": ["planeswalker"], "loyalty": 3}
  ],
  "effects": [
    {"attack_requirement": {"creatures": {"controlled_by": 1}, "targets": {"permanent": 40}}},
    {"attack_requirement_if": {"creatures": {"controlled_by": 1}, "if_attacks": {"ids": [10]}}},
    {"player_must_attack": {"player": 1, "targets": {"any_of": [{"player": 3},
      {"permanents": {"all": [{"type": "planeswalker"}, {"controlled_by": 3}]}}]}}},
    {"cant_attack_target": {"creatures": "any", "targets": {"players": [2]}}},
    {"max_attackers_at": {"targets": {"permanent": 40}, "max": 1}},
    {"attack_cost": {"player": 3, "planeswalkers": true, "amount": {"phyrexian": ["white"]}}},
    {"attack_cost": {"creatures": {"color": "green"}, "amount": {"sacrifice": [{"filter": {"type": "land"}}]}}},
    {"block_cost": {"amount": {"life": 1}, "blockers": {"not": {"color": "blue"}},
                    "attackers": {"controlled_by": 1}}},
    {"blockable_as_though_lacking": {"ability": {"landwalk": {"subtype": "Swamp"}}}},
    {"assigns_attackers_damage": {"player": 2}},
    "blocked_only_within_sector",
    {"prevent_damage": {"sources": {"ids": [20]}}},
    {"prevent_some_damage": {"to": {"player": 2}, "amount": 1}},
    {"prevention_shield": {"to": {"player": 3}, "amount": 2}},
    {"multiply_damage": {"sources": {"controlled_by": 1}, "factor": 2}},
    {"add_damage": {"to": {"player": 3}, "amount": 2}},
    {"damage_cant_be_prevented": {}}
  ],
  "options": {"attack_multiple_players": true}
}"#;

#[test]
fn new_vocabulary_parses_and_round_trips() {
    cr!("508.1d", "508.1h");
    let state = State::from_json(VOCABULARY).expect("parses");
    let again: State = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
    assert_eq!(again, state);
    let p10 = state.permanent(10).unwrap();
    assert_eq!(
        p10.abilities[2],
        Ability::AttackCost(Cost {
            generic: 1,
            colored: vec![Color::Red],
            life: 2,
            ..Cost::default()
        })
    );
    assert_eq!(
        state.permanent(11).unwrap().abilities[3],
        Ability::AttackCost(Cost::generic(2))
    );
    assert_eq!(
        state.permanent(20).unwrap().abilities[0],
        Ability::CanBlockAsThoughLacking {
            ability: AbilityRef::Name("landwalk".into()),
            attackers: Filter::Any
        }
    );
    // The state is usable: requirements and costs are reported.
    let d: AttackDeclaration = serde_json::from_str(
        r#"{"attackers": [{"creature": 10, "target": {"permanent": 40}}],
            "resources": [{"player": 1, "mana": [{"colors": ["red"]}, {"colors": []}],
                           "hand": 0}]}"#,
    )
    .unwrap();
    let chk = check_attackers(&state, &d).unwrap();
    assert!(!chk.requirements.is_empty());
    assert_eq!(chk.costs.len(), 2);
    let back: DeclarationCheck =
        serde_json::from_str(&serde_json::to_string(&chk).unwrap()).unwrap();
    assert_eq!(back, chk);
}

/// The rest of the nversion-combat-3 vocabulary: the seating options, a tax on a set of
/// targets, discard and "other" costs with the resources that pay them, and the JSON of a
/// damage-effects answer and of a scripted policy that answers from the damage dealt.
#[test]
fn seating_options_costs_and_damage_answers_in_json() {
    cr!("803.1a", "508.1h", "508.1j");
    let state = State::from_json(
        r#"{"active_player": 1,
            "players": [{"id": 1, "life": 20}, {"id": 2}, {"id": 3}, {"id": 4}],
            "permanents": [
              {"id": 10, "controller": 1, "types": ["creature"], "power": 2, "toughness": 2},
              {"id": 40, "controller": 2, "types": ["planeswalker"], "loyalty": 3}],
            "effects": [{"attack_cost": {"targets": {"permanents": {"type": "planeswalker"}},
                                         "amount": {"discard": 1,
                                                    "other": ["return an enchantment"]}}}],
            "options": {"attack_left": true, "attack_right": false,
                        "attack_adjacent_only": true}}"#,
    )
    .expect("parses");
    let again: State = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
    assert_eq!(again, state);
    assert_eq!(state.defending_players().unwrap(), vec![2]);
    let decl = |resources: &str| -> AttackDeclaration {
        serde_json::from_str(&format!(
            r#"{{"attackers": [{{"creature": 10, "target": {{"permanent": 40}}}}],
                 "resources": [{resources}]}}"#
        ))
        .unwrap()
    };
    let paid = check_attackers(
        &state,
        &decl(
            r#"{"player": 1, "mana": [{"colors": ["blue"], "amount": 2, "permanent": 30}],
                "hand": 1, "other": ["return an enchantment"]}"#,
        ),
    )
    .unwrap();
    assert!(paid.legal, "{:?}", paid.violations);
    assert_eq!(paid.total.discard, 1);
    let unpaid = check_attackers(&state, &decl(r#"{"player": 1, "hand": 1}"#)).unwrap();
    assert!(unpaid
        .violations
        .iter()
        .any(|v| matches!(v, Violation::CostUnpayable { player: 1, .. })));
    // Player 3 isn't the neighbor to the left.
    let p3: AttackDeclaration =
        serde_json::from_str(r#"{"attackers": [{"creature": 10, "target": {"player": 3}}]}"#)
            .unwrap();
    assert!(!check_attackers(&state, &p3).unwrap().legal);

    let answer: Answer =
        serde_json::from_str(r#"{"apply_damage_effects": {"dealt": [2], "shields_left": [0]}}"#)
            .unwrap();
    assert_eq!(
        answer,
        Answer::ApplyDamageEffects(DamageOutcome {
            dealt: vec![2],
            shields_left: vec![0]
        })
    );
    let policy: Scripted = serde_json::from_str(
        r#"{"answers": [], "fallback_to_first_legal": true,
            "dealt": [{"source": 10, "to": {"player": 2}, "amount": 6}]}"#,
    )
    .unwrap();
    assert_eq!(
        policy.dealt,
        vec![DealtDamage {
            source: 10,
            to: Target::Player(2),
            amount: 6
        }]
    );
}

/// The cost vocabulary written before nversion-combat-3 (numbers for costs, a tax naming a
/// player) still parses, as the same costs.
#[test]
fn earlier_cost_json_still_parses() {
    let effects: Vec<Effect> = serde_json::from_str(
        r#"[{"attack_cost": {"player": 2, "planeswalkers": true, "amount": 2}},
            {"attack_cost": {"player": 3, "amount": 1}},
            {"block_cost": {"amount": 1}}]"#,
    )
    .unwrap();
    assert_eq!(
        effects,
        vec![
            Effect::AttackCost {
                player: Some(2),
                planeswalkers: true,
                targets: None,
                creatures: Filter::Any,
                amount: Cost::generic(2),
            },
            Effect::AttackCost {
                player: Some(3),
                planeswalkers: false,
                targets: None,
                creatures: Filter::Any,
                amount: Cost::generic(1),
            },
            Effect::BlockCost {
                amount: Cost::generic(1),
                blockers: Filter::Any,
                attackers: Filter::Any,
            },
        ]
    );
    let abilities: Vec<Ability> =
        serde_json::from_str(r#"[{"attack_cost": 3}, {"block_cost": 0}]"#).unwrap();
    assert_eq!(
        abilities,
        vec![
            Ability::AttackCost(Cost::generic(3)),
            Ability::BlockCost(Cost::generic(0))
        ]
    );
}
