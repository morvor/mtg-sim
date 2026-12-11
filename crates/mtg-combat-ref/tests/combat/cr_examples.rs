//! Every worked example of CR 506-511 and of the combat keyword rules of 702 that the
//! reference covers.

use mtg_combat_ref::*;
use mtg_data::{cr, cr_example};

use crate::helpers::*;

#[test]
fn ex_508_1c_two_creatures_that_cant_attack_alone_attack_together() {
    cr_example!("508.1c", "each with a restriction that states");
    cr!("506.5");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::CantAttackAlone),
            creature(11, P1, 2, 2).with(Ability::CantAttackAlone),
        ],
    );
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));
    let one = check_attack(&s, &attack_p2(&[10]));
    assert!(!one.legal);
    assert_eq!(
        one.violations,
        vec![Violation::CantAttackAlone { creature: 10 }]
    );
    assert!(legal_attack(&s, &attack_p2(&[])));
}

#[test]
fn ex_508_1d_only_the_creature_that_attacks_if_able_attacks() {
    cr_example!("508.1d", "no more than one creature can attack each turn");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            creature(11, P1, 2, 2),
        ],
    );
    s.effects.push(Effect::MaxAttackers(1));
    let only = check_attack(&s, &attack_p2(&[10]));
    assert!(only.legal, "{:?}", only.violations);
    assert_eq!((only.obeyed, only.max_obeyable), (1, 1));
    // Attacking with the other creature, with both, or with neither is illegal.
    let other = check_attack(&s, &attack_p2(&[11]));
    assert!(has_violation(&other, |v| matches!(
        v,
        Violation::AttackRequirementsNotMaximized { obeyed: 0, max: 1, witness }
            if witness.len() == 1 && witness[0].creature == 10
    )));
    let both = check_attack(&s, &attack_p2(&[10, 11]));
    assert!(has_violation(&both, |v| matches!(
        v,
        Violation::TooManyAttackers {
            max: 1,
            declared: 2
        }
    )));
    assert!(!legal_attack(&s, &attack_p2(&[])));
}

#[test]
fn ex_509_1b_flying_and_shadow_are_cumulative() {
    cr_example!("509.1b", "with flying and shadow can't be blocked");
    cr!("702.9b", "702.28b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2)
                .with(Ability::Flying)
                .with(Ability::Shadow),
            creature(20, P2, 2, 2).with(Ability::Flying),
            creature(21, P2, 2, 2).with(Ability::Shadow),
            creature(22, P2, 2, 2)
                .with(Ability::Flying)
                .with(Ability::Shadow),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    let flyer = check_block(&s, &c, &block(&[(20, &[10])]));
    assert_eq!(
        flyer.violations,
        vec![Violation::Shadow {
            attacker: 10,
            blocker: 20
        }]
    );
    let shadow = check_block(&s, &c, &block(&[(21, &[10])]));
    assert_eq!(
        shadow.violations,
        vec![Violation::Flying {
            attacker: 10,
            blocker: 21
        }]
    );
    assert!(legal_block(&s, &c, &block(&[(22, &[10])])));
}

#[test]
fn ex_509_1c_must_block_with_both_against_menace() {
    cr_example!("509.1c", "the player must block with both creatures");
    cr!("702.111b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::Menace),
            creature(20, P2, 1, 1).with(Ability::BlocksEachCombatIfAble),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
    let first = check_block(&s, &c, &block(&[(20, &[10])]));
    assert!(has_violation(&first, |v| matches!(
        v,
        Violation::Menace {
            attacker: 10,
            blockers: 1
        }
    )));
    let second = check_block(&s, &c, &block(&[(21, &[10])]));
    assert!(has_violation(&second, |v| matches!(
        v,
        Violation::Menace { .. }
    )));
    assert!(has_violation(&second, |v| matches!(
        v,
        Violation::BlockRequirementsNotMaximized {
            obeyed: 0,
            max: 1,
            ..
        }
    )));
    let neither = check_block(&s, &c, &block(&[]));
    assert_eq!(neither.violations.len(), 1);
    assert!(has_violation(&neither, |v| matches!(
        v,
        Violation::BlockRequirementsNotMaximized {
            obeyed: 0,
            max: 1,
            ..
        }
    )));
}

#[test]
fn ex_510_1c_elvish_regrower_divides_damage_freely() {
    cr_example!("510.1c", "Elvish Regrower");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 3).named("Elvish Regrower"),
            creature(20, P2, 2, 3).named("Vampire Spawn"),
            creature(21, P2, 1, 1).named("Helpful Hunter"),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (21, &[10])]));
    let req = only_request(&s, &c);
    assert_eq!(req.chooser, P1);
    let all = legal_assignments(&s, &req, 10_000).unwrap();
    let mut splits: Vec<(u32, u32)> = all
        .iter()
        .map(|a| (a.amount(10, pm(20)), a.amount(10, pm(21))))
        .collect();
    splits.sort();
    // All 4 to the Hunter, 1/3, 2/2, 3/1, or all 4 to the Spawn; nothing to the player.
    assert_eq!(splits, vec![(0, 4), (1, 3), (2, 2), (3, 1), (4, 0)]);
    assert!(all.iter().all(|a| a.amount(10, pl(P2)) == 0));
}

#[test]
fn ex_702_14d_snow_forestwalk_is_not_cancelled() {
    cr_example!("702.14d", "snow Forest");
    cr!("702.14c");
    let mut s = game();
    let walk = Ability::Landwalk(Filter::All(vec![
        Filter::Supertype("Snow".into()),
        Filter::Subtype("Forest".into()),
    ]));
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(walk.clone()),
            creature(20, P2, 2, 2).with(walk),
            land(30, P2, &["Forest"]).sup("Snow"),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    let chk = check_block(&s, &c, &block(&[(20, &[10])]));
    assert_eq!(
        chk.violations,
        vec![Violation::Landwalk {
            attacker: 10,
            blocker: 20,
            land: 30
        }]
    );
    // A non-snow Forest doesn't let the snow forestwalker through.
    s.permanents.retain(|p| p.id != 30);
    add(&mut s, [land(31, P2, &["Forest"])]);
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
}

#[test]
fn ex_702_15e_two_lifelink_creatures_cause_two_life_gain_events() {
    cr_example!("702.15e", "Ajani's Pridemate");
    cr!("702.15b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Lifelink),
            creature(11, P1, 3, 3).with(Ability::Lifelink),
        ],
    );
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(
        r.life_gained,
        vec![
            LifeGain {
                source: 10,
                player: P1,
                amount: 2
            },
            LifeGain {
                source: 11,
                player: P1,
                amount: 3
            }
        ]
    );
    let after = apply_step(&s, &r);
    assert_eq!(after.player(P1).unwrap().life, 25);
    assert_eq!(after.player(P2).unwrap().life, 15);
}

#[test]
fn ex_702_19b_trample_counts_damage_from_other_attackers() {
    cr_example!(
        "702.19b",
        "can block an additional creature blocks two attackers"
    );
    cr!("702.19b", "510.1e");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1),
            creature(11, P1, 3, 3).with(Ability::Trample),
            creature(20, P2, 2, 2).with(Ability::CanBlockAdditional(1)),
        ],
    );
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[(20, &[10, 11])]));
    let req = only_request(&s, &c);
    let ok = Assignment::of(&[(10, &[(pm(20), 1)]), (11, &[(pm(20), 1), (pl(P2), 2)])]);
    assert!(validate(&s, &req, &ok).is_ok());
    // (Then the defending player assigns the blocker's damage.)
    let blocker = Assignment::of(&[(20, &[(pm(11), 2)])]);
    let r = run_scripted(&s, &c, DamageStep::Only, vec![ok, blocker]).unwrap();
    assert_eq!(dealt(&r, 11, pl(P2)), 2);
    assert_eq!(dealt_to(&r, pm(20)), 2);
    // The trampler alone can't get 3 through: the blocker would get only 1.
    let bad = Assignment::of(&[(10, &[(pm(20), 1)]), (11, &[(pl(P2), 3)])]);
    assert!(validate(&s, &req, &bad).is_err());
    assert!(matches!(
        run_scripted(&s, &c, DamageStep::Only, vec![bad]),
        Err(CombatError::IllegalAnswer { decision: 0, .. })
    ));
}

#[test]
fn ex_702_19b_protection_is_ignored_when_assigning_lethal_damage() {
    cr_example!("702.19b", "protection from green");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 6, 6)
                .color(Color::Green)
                .with(Ability::Trample),
            creature(20, P2, 2, 2).with(Ability::Protection(Filter::Color(Color::Green))),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let req = only_request(&s, &c);
    let all = legal_assignments(&s, &req, 10_000).unwrap();
    let mut to_blocker: Vec<u32> = all.iter().map(|a| a.amount(10, pm(20))).collect();
    to_blocker.sort();
    assert_eq!(to_blocker, vec![2, 3, 4, 5, 6]);
    let one = Assignment::of(&[(10, &[(pm(20), 1), (pl(P2), 5)])]);
    assert!(validate(&s, &req, &one).is_err());
}

#[test]
fn ex_702_19c_trample_over_planeswalkers_counts_other_attackers() {
    cr_example!("702.19c", "three loyalty counters");
    cr!("702.19c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1),
            creature(11, P1, 7, 7).with(Ability::TrampleOverPlaneswalkers),
            planeswalker(40, P2, 3),
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(40)), (11, pm(40))]), &block(&[]));
    let req = only_request(&s, &c);
    let ok = Assignment::of(&[(10, &[(pm(40), 1)]), (11, &[(pm(40), 2), (pl(P2), 5)])]);
    assert!(
        validate(&s, &req, &ok).is_ok(),
        "{:?}",
        validate(&s, &req, &ok)
    );
    let r = run_scripted(&s, &c, DamageStep::Only, vec![ok]).unwrap();
    assert_eq!(dealt(&r, 11, pl(P2)), 5);
    let after = apply_step(&s, &r);
    assert_eq!(after.permanent(40).unwrap().loyalty, 0);
    assert_eq!(after.player(P2).unwrap().life, 15);
    // Only 2 to the planeswalker in total: nothing may go to its controller.
    let bad = Assignment::of(&[(10, &[(pm(40), 1)]), (11, &[(pm(40), 1), (pl(P2), 6)])]);
    assert!(validate(&s, &req, &bad).is_err());
}

#[test]
fn ex_702_22h_blocking_one_band_member_blocks_the_band() {
    cr_example!(
        "702.22h",
        "a creature with flying and a creature with swampwalk"
    );
    cr!("702.22h", "702.22c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1)
                .with(Ability::Flying)
                .with(Ability::Banding),
            creature(11, P1, 2, 2).with(Ability::Landwalk(Filter::Subtype("Swamp".into()))),
            creature(20, P2, 2, 2).with(Ability::Flying),
            land(30, P2, &["Swamp"]),
        ],
    );
    let mut a = attack_p2(&[10, 11]);
    a.bands = vec![vec![10, 11]];
    assert!(legal_attack(&s, &a));
    let mut c = combat_after(&s, &a);
    // The swampwalker itself can't be blocked...
    assert!(!legal_block(&s, &c, &block(&[(20, &[11])])));
    // ...but blocking the flyer blocks the whole band.
    let b = block(&[(20, &[10])]);
    assert!(legal_block(&s, &c, &b));
    c.add_blocks(&s, &b).unwrap();
    assert_eq!(c.blockers_of(11), vec![20]);
    assert!(c.is_blocked(11));
}

#[test]
fn ex_702_164b_total_toxic_value() {
    cr_example!("702.164b", "toxic 2 gains toxic 1");
    cr!("702.164c", "120.3g");
    let mut s = game();
    add(
        &mut s,
        [creature(10, P1, 1, 1)
            .with(Ability::Toxic(2))
            .with(Ability::Toxic(1))],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(
        r.events[0].results,
        vec![
            DamageResult::LifeLoss {
                player: P2,
                amount: 1
            },
            DamageResult::PoisonFromToxic {
                player: P2,
                amount: 3
            }
        ]
    );
}
