//! Combat damage assigned by another player or to unusual recipients (510.1): Defensive
//! Formation, Cunning Giant, and "assigns its combat damage as though it weren't blocked" with
//! and without a choice.

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

fn src(source: ObjectId, unblocked: bool, damage: &[(Target, u32)]) -> SourceAssignment {
    SourceAssignment {
        source,
        as_though_unblocked: unblocked,
        damage: damage
            .iter()
            .map(|(to, amount)| DamageAmount {
                to: *to,
                amount: *amount,
            })
            .collect(),
    }
}

/// Defensive Formation: "Rather than the attacking player, you assign the combat damage of
/// each creature attacking you. You can divide that creature's combat damage as you choose
/// among any of the creatures blocking it."
#[test]
fn defensive_formation() {
    ruling!(
        "Defensive Formation",
        "Damage assignment choices from Trample and other things which allow alternative damage assignments for attacking creatures are all made by you."
    );
    cr!("510.1", "510.1c", "702.19b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5).with(Ability::Trample),
            creature(11, P1, 3, 3),
            creature(12, P1, 4, 4).with(Ability::MayAssignAsThoughUnblocked),
            planeswalker(40, P2, 5),
            creature(20, P2, 2, 2),
            creature(21, P2, 1, 1),
            creature(22, P2, 1, 1),
            creature(23, P2, 1, 1),
            creature(24, P2, 1, 1),
        ],
    );
    s.effects
        .push(Effect::AssignsAttackersDamage { player: P2 });
    let c = combat(
        &s,
        &attack(&[(10, pl(P2)), (11, pm(40)), (12, pl(P2))]),
        &block(&[
            (20, &[10]),
            (21, &[10]),
            (22, &[11]),
            (23, &[11]),
            (24, &[12]),
        ]),
    );
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    // Player 1 assigns for the creature attacking the planeswalker; player 2 for the others
    // and for their own blockers.
    let (p1, _) = &r.decisions[0];
    assert_eq!(p1.chooser, P1);
    assert_eq!(
        p1.sources.iter().map(|o| o.source).collect::<Vec<_>>(),
        vec![11]
    );
    let (p2, _) = &r.decisions[1];
    assert_eq!(p2.chooser, P2);
    let trampler = p2.sources.iter().find(|o| o.source == 10).unwrap();
    assert_eq!(trampler.chooser, P2);
    assert!(trampler.recipients.contains(&pl(P2)));
    // Player 2 may put all of the trampler's damage on one blocker...
    let mut rest: Vec<SourceAssignment> = vec![
        src(12, false, &[(pm(24), 4)]),
        src(20, false, &[(pm(10), 2)]),
        src(21, false, &[(pm(10), 1)]),
        src(22, false, &[(pm(11), 1)]),
        src(23, false, &[(pm(11), 1)]),
        src(24, false, &[(pm(12), 1)]),
    ];
    let mut answer = rest.clone();
    answer.insert(0, src(10, false, &[(pm(20), 5)]));
    assert!(validate(&s, p2, &Assignment { sources: answer }).is_ok());
    // ...or trample over to themselves after lethal damage, but not before.
    let mut answer = rest.clone();
    answer.insert(0, src(10, false, &[(pm(20), 2), (pm(21), 1), (pl(P2), 2)]));
    assert!(validate(&s, p2, &Assignment { sources: answer }).is_ok());
    let mut answer = rest.clone();
    answer.insert(0, src(10, false, &[(pm(20), 1), (pl(P2), 4)]));
    assert!(validate(&s, p2, &Assignment { sources: answer }).is_err());
    // "As though it weren't blocked" is their choice too.
    rest[0] = src(12, true, &[(pl(P2), 4)]);
    let mut answer = rest.clone();
    answer.insert(0, src(10, false, &[(pm(20), 5)]));
    assert!(validate(&s, p2, &Assignment { sources: answer }).is_ok());
}

/// Cunning Giant: "If this creature is unblocked, you may have it assign its combat damage to
/// a creature defending player controls."
#[test]
fn cunning_giant() {
    cr!("510.1", "510.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4).with(Ability::MayAssignToDefendingPlayersCreature),
            creature(20, P2, 2, 2),
            creature(21, P2, 3, 3).tapped(),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[]));
    let req = only_request(&s, &c);
    assert_eq!(req.sources[0].alternative_recipients, vec![pm(20), pm(21)]);
    let all = legal_assignments(&s, &req, 1000).unwrap();
    assert_eq!(all.len(), 3);
    let r = run_scripted(
        &s,
        &c,
        DamageStep::Only,
        vec![Assignment {
            sources: vec![src(10, false, &[(pm(21), 4)])],
        }],
    )
    .unwrap();
    assert_eq!(dealt(&r, 10, pm(21)), 4);
    // Not divided among creatures.
    assert!(validate(
        &s,
        &req,
        &Assignment {
            sources: vec![src(10, false, &[(pm(20), 2), (pm(21), 2)])]
        }
    )
    .is_err());
    // Blocked: no such option.
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    assert!(only_request(&s, &c).sources[0]
        .alternative_recipients
        .is_empty());
    // Still blocked when it assigns as though it weren't (Outmaneuver): no such option either.
    s.permanent_mut(10)
        .unwrap()
        .abilities
        .push(Ability::AssignsAsThoughUnblocked);
    let giant = only_request(&s, &c).sources[0].clone();
    assert_eq!(
        (giant.recipients, giant.alternative_recipients),
        (vec![pl(P2)], vec![])
    );

    // Unblocked and attacking a planeswalker that has left the battlefield, it attacks nothing
    // (506.4c, 510.1b), yet may still assign all its damage to a creature defending player
    // controls (reading 29), or assign none.
    cr!("506.4c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4).with(Ability::MayAssignToDefendingPlayersCreature),
            creature(20, P2, 2, 2),
            planeswalker(40, P2, 3),
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(40))]), &block(&[]));
    s.permanents.retain(|p| p.id != 40);
    let req = only_request(&s, &c);
    assert!(req.sources[0].recipients.is_empty());
    assert_eq!(req.sources[0].alternative_recipients, vec![pm(20)]);
    let all = legal_assignments(&s, &req, 100).unwrap();
    assert_eq!(all.len(), 2, "{all:?}");
}

/// Outmaneuver: "X target blocked creatures assign their combat damage this turn as though
/// they weren't blocked." Predatory Focus, once its controller chose to use it, does the same
/// for each of their creatures.
#[test]
fn outmaneuver() {
    ruling!(
        "Outmaneuver",
        "If a creature is attacking a planeswalker, assigning its damage as though it weren’t blocked means the damage is assigned to the planeswalker, not to the defending player."
    );
    ruling!(
        "Outmaneuver",
        "Creatures damage the defending player or planeswalker even if the blocking creatures are no longer there at that time."
    );
    ruling!(
        "Predatory Focus",
        "You can't have any of them deal combat damage to creatures that block them."
    );
    ruling!(
        "Indomitable Might",
        "Even if it assigns damage as though it were not blocked, it will still receive damage from creatures that are blocking it."
    );
    cr!("510.1", "510.1b", "510.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::AssignsAsThoughUnblocked),
            creature(11, P1, 2, 2).with(Ability::AssignsAsThoughUnblocked),
            planeswalker(40, P2, 4),
            creature(20, P2, 2, 2),
            creature(21, P2, 2, 2),
        ],
    );
    let c = combat(
        &s,
        &attack(&[(10, pm(40)), (11, pl(P2))]),
        &block(&[(20, &[10]), (21, &[11])]),
    );
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pm(40)), 3);
    assert_eq!(dealt(&r, 11, pl(P2)), 2);
    assert_eq!(dealt_to(&r, pm(20)) + dealt_to(&r, pm(21)), 0);
    assert_eq!(dealt(&r, 20, pm(10)), 2);
    // No choice: damage to the blocker is illegal.
    let req = &r.decisions[0].0;
    assert!(validate(
        &s,
        req,
        &Assignment {
            sources: vec![
                src(10, false, &[(pm(20), 3)]),
                src(11, false, &[(pl(P2), 2)])
            ]
        }
    )
    .is_err());
    // The blockers gone: still dealt to the planeswalker and player.
    let both = s.clone();
    s.permanents.retain(|p| p.id != 20 && p.id != 21);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pm(40)), 3);
    assert_eq!(dealt(&r, 11, pl(P2)), 2);
    // The planeswalker gone instead: 10 attacks nothing, so as an unblocked creature it
    // assigns no combat damage (510.1b, 506.4c), and none to its blocker either.
    cr!("506.4c");
    let mut s = both;
    s.permanents.retain(|p| p.id != 40);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert!(r.no_damage.contains(&NoDamage {
        source: 10,
        reason: NoDamageReason::NotAttackingAnything
    }));
    assert_eq!(dealt_to(&r, pm(20)), 0);
    assert_eq!(dealt(&r, 20, pm(10)), 2);
}

/// Siege Behemoth: "for each creature you control, you may have that creature assign its
/// combat damage as though it weren't blocked." A choice per creature.
#[test]
fn siege_behemoth() {
    ruling!(
        "Siege Behemoth",
        "You may make a different choice for each creature you control"
    );
    cr!("510.1");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::MayAssignAsThoughUnblocked),
            creature(11, P1, 3, 3).with(Ability::MayAssignAsThoughUnblocked),
            creature(20, P2, 2, 2),
            creature(21, P2, 2, 2),
        ],
    );
    let c = combat(
        &s,
        &attack_p2(&[10, 11]),
        &block(&[(20, &[10]), (21, &[11])]),
    );
    let r = run_scripted(
        &s,
        &c,
        DamageStep::Only,
        vec![
            Assignment {
                sources: vec![
                    src(10, true, &[(pl(P2), 3)]),
                    src(11, false, &[(pm(21), 3)]),
                ],
            },
            Assignment::default(),
        ],
    )
    .unwrap();
    assert_eq!(dealt(&r, 10, pl(P2)), 3);
    assert_eq!(dealt(&r, 11, pm(21)), 3);
}
