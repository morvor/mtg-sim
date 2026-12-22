//! Restrictions on what a creature may attack (508.1c): "can't attack [you / its owner /
//! planeswalkers you control]", "creatures [with a filter] can't attack you", "[player or
//! permanent] can't be attacked", "no more than N creatures can attack [a permanent]", and
//! "can't attack a player it has already attacked this turn".

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

fn cant_attack_target(s: &DeclarationCheck) -> bool {
    has_violation(s, |v| matches!(v, Violation::CantAttackTarget { .. }))
}

/// Form of the Dragon: "Creatures without flying can't attack you." Reverence: "Creatures
/// with power 2 or less can't attack you." Neither stops attacks on planeswalkers.
#[test]
fn creatures_with_a_quality_cant_attack_you() {
    ruling!(
        "Form of the Dragon",
        "Unless some effect explicitly says otherwise, a creature that can’t attack you can still attack a planeswalker you control."
    );
    ruling!(
        "Reverence",
        "a creature that can’t attack you can still attack a planeswalker you control"
    );
    cr!("508.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3),
            creature(11, P1, 3, 3).with(Ability::Flying),
            creature(12, P1, 2, 2).with(Ability::Flying),
            planeswalker(40, P2, 3),
        ],
    );
    s.effects.push(Effect::CantAttackTarget {
        creatures: Filter::Not(Box::new(Filter::Has("flying".into()))),
        targets: Targets::Player(P2),
    });
    s.effects.push(Effect::CantAttackTarget {
        creatures: Filter::PowerAtMost(2),
        targets: Targets::Player(P2),
    });
    assert_eq!(
        check_attack(&s, &attack_p2(&[10])).violations,
        vec![Violation::CantAttackTarget {
            creature: 10,
            target: pl(P2),
            effect: Some(0)
        }]
    );
    assert!(legal_attack(&s, &attack_p2(&[11])));
    assert!(cant_attack_target(&check_attack(&s, &attack_p2(&[12]))));
    assert!(legal_attack(&s, &attack(&[(10, pm(40)), (12, pm(40))])));
    // A creature that must attack attacks the planeswalker instead.
    s.permanent_mut(10)
        .unwrap()
        .abilities
        .push(Ability::AttacksEachCombatIfAble);
    cr!("508.1d");
    assert!(!legal_attack(&s, &attack(&[])));
    assert!(legal_attack(&s, &attack(&[(10, pm(40))])));
}

/// Chronomantic Escape: "Until your next turn, creatures can't attack you." Personal Decoy:
/// "You can't be attacked." (It can.)
#[test]
fn players_and_permanents_that_cant_be_attacked() {
    ruling!(
        "Chronomantic Escape",
        "it modifies the announcement of an attack, not the creatures on the battlefield"
    );
    ruling!(
        "Personal Decoy",
        "Creatures can still attack Personal Decoy, even though they can’t attack you."
    );
    ruling!(
        "The Aetherspark",
        "If an effect causes The Aetherspark to become attached to a creature while it is being attacked, it will continue to be attacked."
    );
    cr!("508.1c", "506.4a");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).sick().with(Ability::Haste),
            planeswalker(40, P2, 5),
            planeswalker(41, P2, 4),
        ],
    );
    s.effects.push(Effect::CantAttackTarget {
        creatures: Filter::Any,
        targets: Targets::Player(P2),
    });
    // The Aetherspark, attached: "can't be attacked".
    s.effects.push(Effect::CantAttackTarget {
        creatures: Filter::Any,
        targets: Targets::Permanent(41),
    });
    assert!(cant_attack_target(&check_attack(&s, &attack_p2(&[10]))));
    assert!(cant_attack_target(&check_attack(
        &s,
        &attack(&[(10, pm(41))])
    )));
    assert!(legal_attack(&s, &attack(&[(10, pm(40))])));
    // Once it's being attacked, the restriction doesn't remove it from combat.
    s.effects.pop();
    let c = combat_after(&s, &attack(&[(10, pm(41))]));
    s.effects.push(Effect::CantAttackTarget {
        creatures: Filter::Any,
        targets: Targets::Permanent(41),
    });
    assert!(c.normalized(&s).1.is_empty());
}

/// Alexios, Deimos of Kosmos: "Alexios attacks each combat if able ... and can't attack its
/// owner." Vow of Duty: "Enchanted creature ... can't attack you or planeswalkers you
/// control."
#[test]
fn creature_cant_attack_a_player() {
    ruling!(
        "Alexios, Deimos of Kosmos",
        "Alexios can attack planeswalkers its owner controls and battles its owner protects."
    );
    cr!("508.1c", "508.1d", "802.3a");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 3, 3)
                .with(Ability::AttacksEachCombatIfAble)
                .with(Ability::CantAttackTargets(Targets::Player(P2))),
            planeswalker(40, P2, 3),
            creature(11, P1, 2, 2).with(Ability::CantAttackTargets(Targets::AnyOf(vec![
                Targets::Player(P3),
                Targets::Permanents(Filter::All(vec![
                    Filter::Type(CardType::Planeswalker),
                    Filter::ControlledBy(P3),
                ])),
            ]))),
            planeswalker(41, P3, 3),
        ],
    );
    assert!(cant_attack_target(&check_attack(
        &s,
        &attack(&[(10, pl(P2))])
    )));
    assert!(legal_attack(&s, &attack(&[(10, pm(40))])));
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));
    assert!(!legal_attack(&s, &attack(&[])));
    assert!(cant_attack_target(&check_attack(
        &s,
        &attack(&[(10, pl(P3)), (11, pm(41))])
    )));
    // "Can attack only" is the complement.
    s.permanent_mut(11).unwrap().abilities = vec![Ability::CantAttackTargets(Targets::Not(
        Box::new(Targets::Player(P2)),
    ))];
    assert!(legal_attack(&s, &attack(&[(10, pl(P3)), (11, pl(P2))])));
    assert!(!legal_attack(&s, &attack(&[(10, pl(P3)), (11, pm(40))])));
}

/// Tomik, Orzhov Lawmage: "Planeswalkers you control have 'No more than one creature can
/// attack this planeswalker each combat.'" Crawlspace: "No more than two creatures can attack
/// you each combat."
#[test]
fn no_more_than_n_can_attack_a_permanent() {
    ruling!(
        "Crawlspace",
        "Your opponents can still attack planeswalkers you control with any number of creatures each combat."
    );
    cr!("508.1c", "508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            creature(11, P1, 2, 2).with(Ability::AttacksIfAble(Targets::Permanent(40))),
            creature(12, P1, 2, 2),
            planeswalker(40, P2, 3),
            planeswalker(41, P2, 3),
        ],
    );
    for pw in [40, 41] {
        s.effects.push(Effect::MaxAttackersAt {
            targets: Targets::Permanent(pw),
            max: 1,
        });
    }
    let two = check_attack(&s, &attack(&[(10, pm(40)), (11, pm(40))]));
    assert_eq!(
        two.violations,
        vec![Violation::TooManyAttackersAt {
            effect: 0,
            max: 1,
            declared: 2
        }]
    );
    // The creature that must attack planeswalker 40 goes there; the other attacks elsewhere.
    assert!(legal_attack(&s, &attack(&[(10, pm(41)), (11, pm(40))])));
    assert!(!legal_attack(&s, &attack(&[(10, pm(40)), (11, pl(P2))])));
    s.effects
        .push(Effect::MaxAttackersAgainst { player: P2, max: 2 });
    assert!(legal_attack(
        &s,
        &attack(&[(10, pl(P2)), (11, pm(40)), (12, pl(P2))])
    ));
}

/// Port Razer, Bloodthirster: "This creature can't attack a player it has already attacked
/// this turn."
#[test]
fn cant_attack_a_player_already_attacked() {
    ruling!(
        "Port Razer",
        "Port Razer's last ability doesn't stop it from attacking a planeswalker or battle during any combat."
    );
    ruling!(
        "Port Razer",
        "Port Razer doesn't have to attack in any additional combat it creates"
    );
    cr!("508.1c", "802.3a");
    let mut s = multiplayer(3);
    let mut razer = creature(10, P1, 4, 3).with(Ability::CantAttackPlayerAttackedThisTurn);
    razer.attacked_players_this_turn = vec![P2];
    add(&mut s, [razer, planeswalker(40, P2, 3)]);
    assert_eq!(
        check_attack(&s, &attack(&[(10, pl(P2))])).violations,
        vec![Violation::AlreadyAttackedPlayer {
            creature: 10,
            player: P2
        }]
    );
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));
    assert!(legal_attack(&s, &attack(&[(10, pm(40))])));
    assert!(legal_attack(&s, &attack(&[])));
}
