//! Declaring attackers (CR 506, 508, 302.6, 310.9, 801-805, 702.3, 702.10).

use mtg_combat_ref::*;
use mtg_data::cr;

use crate::helpers::*;

#[test]
fn who_can_attack() {
    cr!("508.1a", "302.6", "702.10b", "506.3", "702.3b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2).tapped(),
            creature(12, P1, 2, 2).sick(),
            creature(13, P1, 2, 2).sick().with(Ability::Haste),
            creature(14, P1, 2, 2).also(CardType::Battle),
            perm(15, P1, &[CardType::Artifact]),
            creature(16, P1, 0, 4).with(Ability::Defender),
            creature(17, P1, 0, 4)
                .with(Ability::Defender)
                .with(Ability::CanAttackAsThoughNoDefender),
            creature(18, P2, 2, 2),
            creature(19, P1, 2, 2).with(Ability::CantAttack),
        ],
    );
    assert!(legal_attack(&s, &attack_p2(&[10, 13, 17])));
    let v = |id| check_attack(&s, &attack_p2(&[id])).violations;
    assert_eq!(v(11), vec![Violation::Tapped { creature: 11 }]);
    assert_eq!(v(12), vec![Violation::SummoningSick { creature: 12 }]);
    assert_eq!(v(14), vec![Violation::IsBattle { creature: 14 }]);
    assert_eq!(v(15), vec![Violation::NotACreature { creature: 15 }]);
    assert_eq!(v(16), vec![Violation::Defender { creature: 16 }]);
    assert_eq!(
        v(18),
        vec![Violation::NotControlledByDeclaringPlayer { creature: 18 }]
    );
    assert_eq!(v(19), vec![Violation::CantAttack { creature: 19 }]);
    let twice = check_attack(&s, &attack(&[(10, pl(P2)), (10, pl(P2))]));
    assert!(has_violation(&twice, |x| *x == Violation::DeclaredTwice { creature: 10 }));
}

#[test]
fn what_can_be_attacked() {
    cr!("506.2", "506.3", "508.1b", "310.9b", "310.5");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            planeswalker(40, P2, 3),
            planeswalker(41, P1, 3),
            // A Siege the active player controls, protected by the opponent.
            battle(50, P1, P2, 5),
            // A battle the active player protects.
            battle(51, P2, P1, 5),
            creature(20, P2, 2, 2),
        ],
    );
    for t in [pl(P2), pm(40), pm(50)] {
        let chk = check_attack(&s, &attack(&[(10, t)]));
        assert!(chk.legal, "{t:?}: {:?}", chk.violations);
    }
    for t in [pl(P1), pm(41), pm(51), pm(20), pm(99)] {
        let chk = check_attack(&s, &attack(&[(10, t)]));
        assert!(
            has_violation(&chk, |v| matches!(v, Violation::InvalidAttackTarget { .. })),
            "{t:?} should not be attackable"
        );
    }
}

#[test]
fn attack_requirements_yield_to_costs() {
    cr!("508.1d", "508.1h");
    let mut s = game();
    add(
        &mut s,
        [creature(10, P1, 2, 2)
            .with(Ability::AttacksEachCombatIfAble)
            .with(Ability::AttackCost(1))],
    );
    // The cost need not be paid, so not attacking is legal.
    let none = check_attack(&s, &attack_p2(&[]));
    assert!(none.legal);
    assert_eq!((none.obeyed, none.max_obeyable), (0, 0));
    // Attacking and paying is legal too, and reports the total cost.
    let mut d = attack_p2(&[10]);
    d.max_payable = Some(1);
    let paid = check_attack(&s, &d);
    assert!(paid.legal);
    assert_eq!(paid.total_cost, 1);
    // Unless the player can't pay.
    d.max_payable = Some(0);
    let broke = check_attack(&s, &d);
    assert_eq!(
        broke.violations,
        vec![Violation::CostUnaffordable {
            total: 1,
            max_payable: 0
        }]
    );
}

#[test]
fn requirement_counts_each_instance() {
    cr!("508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2)
                .with(Ability::AttacksEachCombatIfAble)
                .with(Ability::AttacksEachCombatIfAble),
            creature(11, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
        ],
    );
    s.effects.push(Effect::MaxAttackers(1));
    // Attacking with the creature with two requirements obeys more.
    let a = check_attack(&s, &attack_p2(&[10]));
    assert!(a.legal);
    assert_eq!((a.obeyed, a.max_obeyable), (2, 2));
    let b = check_attack(&s, &attack_p2(&[11]));
    assert!(!b.legal);
}

#[test]
fn requirement_not_obeyable_is_not_required() {
    cr!("508.1d", "506.7");
    let mut s = game();
    add(
        &mut s,
        [creature(10, P1, 2, 2)
            .tapped()
            .with(Ability::AttacksEachCombatIfAble)],
    );
    let chk = check_attack(&s, &attack_p2(&[]));
    assert!(chk.legal);
    assert_eq!(chk.requirements.len(), 1);
    assert!(!chk.requirements[0].obeyed);
}

#[test]
fn ensnaring_style_cant_attack_effect() {
    cr!("508.1c");
    let mut s = game();
    add(&mut s, [creature(10, P1, 3, 3), creature(11, P1, 1, 1)]);
    s.effects
        .push(Effect::CantAttack(Filter::PowerGreaterThan(2)));
    assert!(legal_attack(&s, &attack_p2(&[11])));
    assert_eq!(
        check_attack(&s, &attack_p2(&[10])).violations,
        vec![Violation::CantAttackByEffect {
            creature: 10,
            effect: 0
        }]
    );
}

#[test]
fn multiplayer_attacks_and_range_of_influence() {
    cr!("802.2", "802.3", "801.3", "506.2a");
    let mut s = multiplayer(5);
    for p in &mut s.players {
        p.range_of_influence = Some(1);
    }
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            planeswalker(40, P4, 3),
            // Siege controlled by player 3 (out of range), protected by player 2 (in range).
            battle(50, P3, P2, 4),
            // Siege controlled by player 2, protected by player 3 (out of range).
            battle(51, P2, P3, 4),
        ],
    );
    // Seats 1..5: players 2 and 5 are within one seat of player 1.
    assert!(legal_attack(&s, &attack(&[(10, pl(P2)), (11, pl(5))])));
    assert!(legal_attack(&s, &attack(&[(10, pm(50))])));
    for t in [pl(P3), pl(P4), pm(40), pm(51)] {
        assert!(
            !legal_attack(&s, &attack(&[(10, t)])),
            "{t:?} is outside the range of influence"
        );
    }
}

#[test]
fn single_defending_player_in_multiplayer_without_options() {
    cr!("506.2a", "507.1");
    let mut s = multiplayer(3);
    s.options.attack_multiple_players = false;
    add(&mut s, [creature(10, P1, 2, 2)]);
    assert!(matches!(
        check_attackers(&s, &attack_p2(&[10])),
        Err(CombatError::InvalidState(_))
    ));
    s.options.defending_player = Some(P3);
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));
    assert!(!legal_attack(&s, &attack(&[(10, pl(P2))])));
}

#[test]
fn shared_team_turns_one_combined_attack() {
    cr!("805.10a", "805.10b");
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    s.players[0].team = Some(1);
    s.players[1].team = Some(1);
    s.players[2].team = Some(2);
    s.players[3].team = Some(2);
    s.options.shared_team_turns = true;
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::CantAttackAlone),
            creature(11, P2, 2, 2),
            planeswalker(40, P2, 3),
        ],
    );
    // Teammates attack together; the combined attack is checked as a whole.
    assert!(legal_attack(&s, &attack(&[(10, pl(P3)), (11, pl(P4))])));
    assert!(!legal_attack(&s, &attack(&[(10, pl(P3))])));
    // A teammate is not a defending player, nor is a teammate's planeswalker.
    assert!(!legal_attack(&s, &attack(&[(11, pl(P1))])));
    assert!(!legal_attack(&s, &attack(&[(11, pm(40))])));
}

#[test]
fn attack_requirement_witness_respects_attack_taxes_on_planeswalkers() {
    cr!("508.1d");
    // Attacking the player costs {2}; attacking the planeswalker is free, so the
    // creature that attacks if able must attack the planeswalker.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            planeswalker(40, P2, 3),
        ],
    );
    s.effects.push(Effect::AttackCost {
        player: P2,
        planeswalkers: false,
        amount: 2,
    });
    let none = check_attack(&s, &attack_p2(&[]));
    assert!(has_violation(&none, |v| matches!(
        v,
        Violation::AttackRequirementsNotMaximized { witness, .. }
            if witness == &vec![DeclaredAttacker { creature: 10, target: pm(40) }]
    )));
    assert!(legal_attack(&s, &attack(&[(10, pm(40))])));
    // Paying to attack the player also obeys the requirement.
    assert!(legal_attack(&s, &attack_p2(&[10])));
}

#[test]
fn a_paid_cost_doesnt_excuse_requirements() {
    cr!("508.1d", "508.1h", "506.5");
    // 10 attacks each combat if able but can't attack alone; 11 attacks only if its
    // controller pays {1}.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 3)
                .with(Ability::AttacksEachCombatIfAble)
                .with(Ability::CantAttackAlone),
            creature(11, P1, 2, 2).with(Ability::AttackCost(1)),
        ],
    );
    // Not paying: 10 can't attack alone, so nobody has to attack.
    assert!(legal_attack(&s, &attack_p2(&[])));
    // Paying for 11 makes 10 able to attack: then it must.
    let alone = check_attack(&s, &attack_p2(&[11]));
    assert!(has_violation(&alone, |v| matches!(
        v,
        Violation::AttackRequirementsNotMaximized { obeyed: 0, max: 1, witness }
            if witness.len() == 2
    )));
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));

    // Paying for one creature never obliges paying for another: under a Propaganda, paying
    // for 20 to attack doesn't make 21 (which must attack) attack.
    let mut s = game();
    add(
        &mut s,
        [
            creature(20, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            creature(21, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
        ],
    );
    s.effects.push(Effect::AttackCost {
        player: P2,
        planeswalkers: false,
        amount: 2,
    });
    let one = check_attack(&s, &attack_p2(&[20]));
    assert!(one.legal, "{:?}", one.violations);
    assert_eq!((one.obeyed, one.max_obeyable, one.total_cost), (1, 1, 2));
}

#[test]
fn no_requirements_no_search() {
    cr!("508.1d");
    // Far more creatures than the requirement search could enumerate, but nothing to obey.
    let mut s = game();
    for i in 0..40 {
        add(&mut s, [creature(100 + i, P1, 1, 1)]);
    }
    let chk = check_attack(&s, &attack_p2(&[100, 101]));
    assert!(chk.legal);
    assert_eq!(chk.max_obeyable, 0);
}

#[test]
fn search_cap_is_reported() {
    cr!("508.1d");
    let mut s = game();
    for i in 0..24 {
        add(&mut s, [creature(100 + i, P1, 1, 1)]);
    }
    add(
        &mut s,
        [creature(200, P1, 1, 1).with(Ability::AttacksEachCombatIfAble)],
    );
    assert!(matches!(
        check_attackers(&s, &attack_p2(&[200])),
        Err(CombatError::SearchTooLarge { .. })
    ));
}
