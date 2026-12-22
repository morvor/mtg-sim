//! Attacking and blocking together: requirements whose condition is another creature
//! attacking (Ekundu Cyclops, Viashino Bey, War's Toll), and restrictions that need other
//! creatures to attack or block too (Scarred Puma, Okk, Orcish Conscripts). CR 508.1c-d,
//! 509.1b.

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

fn ekundu() -> Ability {
    Ability::AttacksIfAnotherAttacks(Filter::Any)
}

/// Ekundu Cyclops: "If a creature you control attacks, this creature also attacks if able."
#[test]
fn ekundu_cyclops() {
    cr!("508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 4).with(ekundu()),
            creature(11, P1, 2, 2),
        ],
    );
    assert!(legal_attack(&s, &attack_p2(&[])));
    assert!(legal_attack(&s, &attack_p2(&[10])));
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));
    let alone = check_attack(&s, &attack_p2(&[11]));
    assert!(has_violation(&alone, |v| matches!(
        v,
        Violation::AttackRequirementsNotMaximized {
            obeyed: 0,
            max: 1,
            ..
        }
    )));
    // Unable to attack: the others are free.
    s.permanent_mut(10).unwrap().tapped = true;
    assert!(legal_attack(&s, &attack_p2(&[11])));
    // Two of them: neither or both.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 4).with(ekundu()),
            creature(12, P1, 3, 4).with(ekundu()),
        ],
    );
    assert!(legal_attack(&s, &attack_p2(&[])));
    assert!(legal_attack(&s, &attack_p2(&[10, 12])));
    assert!(!legal_attack(&s, &attack_p2(&[10])));
    // Two-Headed Giant: "a creature you control" isn't the teammate's (805.10a: each team
    // member is an attacking player with creatures of their own).
    cr!("805.10a");
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    for (i, t) in [1, 1, 2, 2].into_iter().enumerate() {
        s.players[i].team = Some(t);
    }
    s.options.shared_team_turns = true;
    add(
        &mut s,
        [
            creature(10, P1, 3, 4).with(Ability::AttacksIfAnotherAttacks(Filter::ControlledBy(P1))),
            creature(11, P1, 2, 2),
            creature(20, P2, 2, 2),
        ],
    );
    assert!(legal_attack(&s, &attack(&[(20, pl(P3))])));
    assert!(!legal_attack(&s, &attack(&[(11, pl(P3)), (20, pl(P3))])));
    assert!(legal_attack(
        &s,
        &attack(&[(10, pl(P4)), (11, pl(P3)), (20, pl(P3))])
    ));
}

/// A creature that "attacks each combat if able" with an Ekundu Cyclops under "no more than
/// one creature can attack each combat": the Cyclops can't join, so the other attacks alone.
#[test]
fn conditional_requirement_that_cant_be_met() {
    cr!("508.1c", "508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 4).with(ekundu()),
            creature(11, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
        ],
    );
    s.effects.push(Effect::MaxAttackers(1));
    assert!(legal_attack(&s, &attack_p2(&[11])));
    assert!(!legal_attack(&s, &attack_p2(&[])));
    assert!(!legal_attack(&s, &attack_p2(&[10])));
}

/// Viashino Bey: "If this creature attacks, all creatures you control attack if able."
#[test]
fn viashino_bey() {
    ruling!(
        "Viashino Bey",
        "The ability is not a triggered ability. It is a constraint on declaring an attack."
    );
    cr!("508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4),
            creature(11, P1, 2, 2),
            creature(12, P1, 2, 2).tapped(),
            creature(13, P1, 2, 2).with(Ability::AttackCost(1.into())),
        ],
    );
    s.effects.push(Effect::AttackRequirementIf {
        creatures: Filter::ControlledBy(P1),
        if_attacks: Filter::Ids(vec![10]),
    });
    assert!(legal_attack(&s, &attack_p2(&[])));
    assert!(legal_attack(&s, &attack_p2(&[11])));
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));
    assert!(!legal_attack(&s, &attack_p2(&[10])));
    // 13 joins only if its cost is paid, which isn't required (508.1d).
    assert!(legal_attack(&s, &attack_p2(&[10, 11, 13])));
}

/// War's Toll: "If a creature an opponent controls attacks, all creatures that opponent
/// controls attack if able." Under a Propaganda, attacking with one creature doesn't oblige
/// paying for the others.
#[test]
fn wars_toll() {
    cr!("508.1d", "508.1h");
    let mut s = game();
    add(&mut s, [creature(10, P1, 2, 2), creature(11, P1, 2, 2)]);
    s.effects.push(Effect::AttackRequirementIf {
        creatures: Filter::ControlledBy(P1),
        if_attacks: Filter::ControlledBy(P1),
    });
    assert!(!legal_attack(&s, &attack_p2(&[10])));
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));
    s.effects.push(tax(P2, false, 2));
    assert!(legal_attack(&s, &attack_p2(&[10])));
    // A planeswalker the tax doesn't cover: the other one must attack it.
    add(&mut s, [planeswalker(40, P2, 3)]);
    assert!(!legal_attack(&s, &attack_p2(&[10])));
    assert!(legal_attack(&s, &attack(&[(10, pl(P2)), (11, pm(40))])));
}

/// Scarred Puma: "This creature can't attack unless a black or green creature also attacks."
#[test]
fn scarred_puma() {
    ruling!(
        "Scarred Puma",
        "It means “a black or green creature other than itself attacks”."
    );
    cr!("508.1c");
    let puma = Ability::CantAttackUnlessOthersAttack {
        filter: Filter::AnyOf(vec![
            Filter::Color(Color::Black),
            Filter::Color(Color::Green),
        ]),
        at_least: 1,
    };
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 1).color(Color::Red).with(puma),
            creature(11, P1, 2, 2).color(Color::Green),
            creature(12, P1, 2, 2).color(Color::White),
        ],
    );
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));
    assert_eq!(
        check_attack(&s, &attack_p2(&[10, 12])).violations,
        vec![Violation::CantAttackUnlessOthersAttack { creature: 10 }]
    );
    // Green itself: still needs another.
    s.permanent_mut(10).unwrap().colors = vec![Color::Green];
    assert!(!legal_attack(&s, &attack_p2(&[10])));
    // With "attacks each combat if able", it must attack together with the green creature.
    s.permanent_mut(10)
        .unwrap()
        .abilities
        .push(Ability::AttacksEachCombatIfAble);
    cr!("508.1d");
    assert!(!legal_attack(&s, &attack_p2(&[])));
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));
}

/// Okk: "This creature can't attack unless a creature with greater power also attacks. This
/// creature can't block unless a creature with greater power also blocks."
#[test]
fn okk() {
    cr!("508.1c", "509.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4)
                .with(Ability::CantAttackUnlessOthersAttack {
                    filter: Filter::PowerGreaterThan(4),
                    at_least: 1,
                })
                .with(Ability::CantBlockUnlessOthersBlock {
                    filter: Filter::PowerGreaterThan(4),
                    at_least: 1,
                }),
            creature(11, P1, 4, 4),
            creature(12, P1, 5, 5),
        ],
    );
    assert!(!legal_attack(&s, &attack_p2(&[10, 11])));
    assert!(legal_attack(&s, &attack_p2(&[10, 12])));
    // As a blocker (player 2 attacks).
    s.active_player = P2;
    add(&mut s, [creature(20, P2, 2, 2), creature(21, P2, 2, 2)]);
    let c = combat_after(&s, &attack(&[(20, pl(P1)), (21, pl(P1))]));
    assert_eq!(
        check_block(&s, &c, &block(&[(10, &[20]), (11, &[21])])).violations,
        vec![Violation::CantBlockUnlessOthersBlock { creature: 10 }]
    );
    assert!(legal_block(&s, &c, &block(&[(10, &[20]), (12, &[21])])));
}

/// Orcish Conscripts: "This creature can't attack unless at least two other creatures
/// attack. This creature can't block unless at least two other creatures block."
#[test]
fn orcish_conscripts() {
    cr!("508.1c", "509.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2)
                .with(Ability::CantAttackUnlessOthersAttack {
                    filter: Filter::Any,
                    at_least: 2,
                })
                .with(Ability::CantBlockUnlessOthersBlock {
                    filter: Filter::Any,
                    at_least: 2,
                }),
            creature(11, P1, 2, 2),
            creature(12, P1, 2, 2),
        ],
    );
    assert!(!legal_attack(&s, &attack_p2(&[10, 11])));
    assert!(legal_attack(&s, &attack_p2(&[10, 11, 12])));
    s.active_player = P2;
    add(&mut s, [creature(20, P2, 2, 2)]);
    let c = combat_after(&s, &attack(&[(20, pl(P1))]));
    assert!(!legal_block(&s, &c, &block(&[(10, &[20]), (11, &[20])])));
    assert!(legal_block(
        &s,
        &c,
        &block(&[(10, &[20]), (11, &[20]), (12, &[20])])
    ));
}
