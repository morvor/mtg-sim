//! Banding and "bands with other" (CR 702.22).

use mtg_combat_ref::*;
use mtg_data::cr;

use crate::helpers::*;

#[test]
fn band_composition() {
    cr!("702.22c", "508.1e");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1).with(Ability::Banding),
            creature(11, P1, 1, 1).with(Ability::Banding),
            creature(12, P1, 2, 2),
            creature(13, P1, 2, 2),
            creature(14, P1, 2, 2).with(Ability::BandsWithOther(Filter::Subtype("Wolf".into()))),
        ],
    );
    let band = |ids: &[ObjectId]| {
        let mut a = attack_p2(ids);
        a.bands = vec![ids.to_vec()];
        check_attack(&s, &a)
    };
    assert!(
        band(&[10, 11, 12]).legal,
        "any number with banding, one without"
    );
    assert!(has_violation(&band(&[10, 12, 13]), |v| matches!(
        v,
        Violation::IllegalBand { .. }
    )));
    assert!(!band(&[12, 13]).legal);
    // "bands with other" counts as a creature without banding for ordinary banding.
    assert!(!band(&[10, 12, 14]).legal);
    assert!(band(&[10, 14]).legal);
    // Two bands, but a creature can be in only one.
    let mut a = attack_p2(&[10, 11, 12, 13]);
    a.bands = vec![vec![10, 12], vec![11, 13]];
    assert!(check_attack(&s, &a).legal);
    a.bands = vec![vec![10, 12], vec![10, 13]];
    assert!(has_violation(&check_attack(&s, &a), |v| *v
        == Violation::BandMemberInTwoBands { creature: 10 }));
    // Band members must be attacking.
    let mut a = attack_p2(&[10]);
    a.bands = vec![vec![10, 12]];
    assert!(has_violation(&check_attack(&s, &a), |v| *v
        == Violation::BandMemberNotAttacking { creature: 12 }));
}

#[test]
fn bands_with_other_quality() {
    cr!("702.22c", "702.22b");
    let wolves = Filter::Name("Wolves of the Hunt".into());
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1)
                .named("Wolves of the Hunt")
                .with(Ability::BandsWithOther(wolves.clone())),
            creature(11, P1, 1, 1).named("Wolves of the Hunt"),
            creature(12, P1, 1, 1).named("Wolves of the Hunt"),
            creature(13, P1, 1, 1),
        ],
    );
    let band = |ids: &[ObjectId]| {
        let mut a = attack_p2(ids);
        a.bands = vec![ids.to_vec()];
        check_attack(&s, &a).legal
    };
    assert!(
        band(&[10, 11, 12]),
        "any number of other creatures with the quality"
    );
    assert!(!band(&[10, 11, 13]));
    // Without the ability, Wolves don't band.
    assert!(!band(&[11, 12]));
}

#[test]
fn band_attacks_one_target() {
    cr!("702.22d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1).with(Ability::Banding),
            creature(11, P1, 1, 1),
            planeswalker(40, P2, 3),
        ],
    );
    let mut a = attack(&[(10, pl(P2)), (11, pm(40))]);
    a.bands = vec![vec![10, 11]];
    assert!(has_violation(&check_attack(&s, &a), |v| matches!(
        v,
        Violation::BandSplitTargets { .. }
    )));
    let mut a = attack(&[(10, pm(40)), (11, pm(40))]);
    a.bands = vec![vec![10, 11]];
    assert!(legal_attack(&s, &a));
}

#[test]
fn defending_player_assigns_damage_of_creatures_blocked_by_banding() {
    cr!("702.22j", "702.19b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 6, 6).with(Ability::Trample),
            creature(20, P2, 1, 1).with(Ability::Banding),
            creature(21, P2, 1, 4),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (21, &[10])]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    // The active player has nothing to assign; the defending player assigns both the
    // attacker's damage and its own blockers'.
    assert_eq!(r.decisions.len(), 1);
    let req = &r.decisions[0].0;
    assert_eq!(req.chooser, P2);
    let all = legal_assignments(&s, req, 10_000).unwrap();
    // The trampler's 6 damage goes only among the blockers, as the defending player
    // chooses (no lethal-damage ordering, nothing to the player).
    assert!(all.iter().all(|a| a.amount(10, pl(P2)) == 0));
    assert!(all
        .iter()
        .any(|a| a.amount(10, pm(20)) == 6 && a.amount(10, pm(21)) == 0));
    assert!(all
        .iter()
        .any(|a| a.amount(10, pm(20)) == 0 && a.amount(10, pm(21)) == 6));
    assert_eq!(all.len(), 7);
}

#[test]
fn active_player_assigns_damage_of_creatures_blocking_a_band() {
    cr!("702.22k", "702.22h");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1).with(Ability::Banding),
            creature(11, P1, 3, 3),
            creature(20, P2, 4, 4),
        ],
    );
    let mut a = attack_p2(&[10, 11]);
    a.bands = vec![vec![10, 11]];
    let c = combat(&s, &a, &block(&[(20, &[11])]));
    assert_eq!(c.blockers_of(10), vec![20]);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(r.decisions.len(), 1);
    let req = &r.decisions[0].0;
    assert_eq!(req.chooser, P1);
    let blocker = req.sources.iter().find(|o| o.source == 20).unwrap();
    assert_eq!(blocker.chooser, P1);
    // The active player may put all 4 of the blocker's damage on the banding 1/1.
    let ans = Assignment::of(&[
        (10, &[(pm(20), 1)]),
        (11, &[(pm(20), 3)]),
        (20, &[(pm(10), 4)]),
    ]);
    let r = run_scripted(&s, &c, DamageStep::Only, vec![ans]).unwrap();
    assert_eq!(dealt(&r, 20, pm(10)), 4);
    assert_eq!(dealt(&r, 20, pm(11)), 0);
}

#[test]
fn bands_with_other_blockers_take_over_assignment() {
    cr!("702.22j");
    let dinos = Filter::Subtype("Dinosaur".into());
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4),
            creature(20, P2, 1, 1)
                .sub("Dinosaur")
                .with(Ability::BandsWithOther(dinos.clone())),
            creature(21, P2, 1, 1).sub("Dinosaur"),
            creature(22, P2, 1, 1),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (21, &[10])]));
    assert_eq!(only_request(&s, &c).chooser, P2);
    // With a non-Dinosaur partner instead, the attacking player assigns.
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (22, &[10])]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(r.decisions[0].0.chooser, P1);
    assert_eq!(r.decisions[0].0.sources[0].source, 10);
}

#[test]
fn removed_attacker_leaves_its_band() {
    cr!("702.22f", "702.22e");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1).with(Ability::Banding),
            creature(11, P1, 3, 3),
            creature(12, P1, 3, 3).with(Ability::Banding),
        ],
    );
    let mut a = attack_p2(&[10, 11, 12]);
    a.bands = vec![vec![10, 11, 12]];
    let mut c = combat_after(&s, &a);
    // Losing banding doesn't break the band.
    s.permanent_mut(10).unwrap().abilities.clear();
    assert_eq!(c.normalized(&s).0.bands, vec![vec![10, 11, 12]]);
    c.remove(12);
    assert_eq!(c.bands, vec![vec![10, 11]]);
}

/// README reading 4: requirements, like restrictions, are judged on the declared pairs; the
/// blocks that spread to the rest of the band don't obey them.
#[test]
fn requirements_are_judged_on_declared_pairs() {
    cr!("509.1c", "702.22h");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1).with(Ability::Banding),
            creature(11, P1, 2, 2)
                .with(Ability::MustBeBlockedIfAble)
                .with(Ability::Shadow),
            creature(20, P2, 2, 2),
        ],
    );
    let mut a = attack_p2(&[10, 11]);
    a.bands = vec![vec![10, 11]];
    let c = combat_after(&s, &a);
    // 20 can't be declared to block the shadow creature, so its requirement can't be
    // obeyed: 20 needn't block, and blocking its bandmate doesn't count.
    let none = check_block(&s, &c, &block(&[]));
    assert!(none.legal);
    assert_eq!(none.max_obeyable, 0);
    let mate = check_block(&s, &c, &block(&[(20, &[10])]));
    assert!(mate.legal);
    assert_eq!(mate.obeyed, 0);
    // Without shadow, 20 must be declared on 11 itself.
    s.permanent_mut(11).unwrap().abilities = vec![Ability::MustBeBlockedIfAble];
    let c = combat_after(&s, &a);
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
}
