//! Declaring blockers (CR 509, 310.9c, 802.4, 805.10d) and the evasion abilities of 702.

use mtg_combat_ref::*;
use mtg_data::cr;

use crate::helpers::*;

/// One attacker (10) with the given abilities, attacking player 2.
fn attacker_with(abilities: &[Ability], colors: &[Color], power: i64) -> State {
    let mut s = game();
    let mut a = creature(10, P1, power, 2);
    a.abilities = abilities.to_vec();
    a.colors = colors.to_vec();
    add(&mut s, [a]);
    s
}

fn can_block(s: &State, blocker: Permanent) -> bool {
    let mut s = s.clone();
    let id = blocker.id;
    add(&mut s, [blocker]);
    let c = combat_after(&s, &attack_p2(&[10]));
    legal_block(&s, &c, &block(&[(id, &[10])]))
}

#[test]
fn who_can_block() {
    cr!("509.1a", "506.3");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(20, P2, 2, 2).tapped(),
            creature(21, P2, 2, 2).also(CardType::Battle),
            creature(22, P2, 2, 2).with(Ability::CantBlock),
            creature(23, P1, 2, 2),
            creature(24, P2, 2, 2).sick(),
            perm(25, P2, &[CardType::Artifact]),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    let v = |b| check_block(&s, &c, &block(&[(b, &[10])])).violations;
    assert_eq!(v(20), vec![Violation::Tapped { creature: 20 }]);
    assert_eq!(v(21), vec![Violation::IsBattle { creature: 21 }]);
    assert_eq!(v(22), vec![Violation::CantBlock { creature: 22 }]);
    assert!(has_violation(
        &check_block(&s, &c, &block(&[(23, &[10])])),
        |x| *x == Violation::NotControlledByDeclaringPlayer { creature: 23 }
    ));
    // Summoning sickness doesn't stop blocking.
    assert!(v(24).is_empty());
    assert_eq!(v(25), vec![Violation::NotACreature { creature: 25 }]);
    // Declared as a blocker but blocking nothing.
    assert_eq!(
        check_block(&s, &c, &block(&[(24, &[])])).violations,
        vec![Violation::BlocksNothing { blocker: 24 }]
    );
    // Blocking something that isn't attacking.
    assert!(has_violation(
        &check_block(&s, &c, &block(&[(24, &[23])])),
        |x| matches!(x, Violation::NotBlockable { .. })
    ));
}

#[test]
fn one_blocker_blocks_one_attacker_unless_it_can_block_more() {
    cr!("509.1a");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1),
            creature(11, P1, 1, 1),
            creature(12, P1, 1, 1),
            creature(20, P2, 2, 2),
            creature(21, P2, 2, 2).with(Ability::CanBlockAdditional(1)),
            creature(22, P2, 2, 2).with(Ability::CanBlockAnyNumber),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11, 12]));
    assert_eq!(
        check_block(&s, &c, &block(&[(20, &[10, 11])])).violations,
        vec![Violation::TooManyAttackersBlocked {
            blocker: 20,
            max: 1,
            declared: 2
        }]
    );
    assert!(legal_block(&s, &c, &block(&[(21, &[10, 11])])));
    assert!(!legal_block(&s, &c, &block(&[(21, &[10, 11, 12])])));
    assert!(legal_block(&s, &c, &block(&[(22, &[10, 11, 12])])));
}

#[test]
fn flying_and_reach() {
    cr!("702.9b", "702.17b");
    let s = attacker_with(&[Ability::Flying], &[], 2);
    assert!(!can_block(&s, creature(20, P2, 2, 2)));
    assert!(can_block(&s, creature(20, P2, 2, 2).with(Ability::Flying)));
    assert!(can_block(&s, creature(20, P2, 2, 2).with(Ability::Reach)));
    // A creature with flying can block one without.
    let s = attacker_with(&[], &[], 2);
    assert!(can_block(&s, creature(20, P2, 2, 2).with(Ability::Flying)));
}

#[test]
fn shadow_both_ways() {
    cr!("702.28b");
    let s = attacker_with(&[], &[], 2);
    assert!(!can_block(&s, creature(20, P2, 2, 2).with(Ability::Shadow)));
    let s = attacker_with(&[Ability::Shadow], &[], 2);
    assert!(!can_block(&s, creature(20, P2, 2, 2)));
    assert!(can_block(&s, creature(20, P2, 2, 2).with(Ability::Shadow)));
}

#[test]
fn horsemanship() {
    cr!("702.31b");
    let s = attacker_with(&[Ability::Horsemanship], &[], 2);
    assert!(!can_block(&s, creature(20, P2, 2, 2).with(Ability::Flying)));
    assert!(can_block(
        &s,
        creature(20, P2, 2, 2).with(Ability::Horsemanship)
    ));
    let s = attacker_with(&[], &[], 2);
    assert!(can_block(
        &s,
        creature(20, P2, 2, 2).with(Ability::Horsemanship)
    ));
}

#[test]
fn fear() {
    cr!("702.36b");
    let s = attacker_with(&[Ability::Fear], &[Color::Black], 2);
    assert!(!can_block(&s, creature(20, P2, 2, 2).color(Color::White)));
    assert!(can_block(&s, creature(20, P2, 2, 2).color(Color::Black)));
    assert!(can_block(
        &s,
        creature(20, P2, 2, 2).also(CardType::Artifact)
    ));
    // A noncreature artifact-ness isn't enough... an artifact creature is required: a
    // white artifact creature can.
    assert!(can_block(
        &s,
        creature(20, P2, 2, 2)
            .also(CardType::Artifact)
            .color(Color::White)
    ));
}

#[test]
fn intimidate() {
    cr!("702.13b");
    let s = attacker_with(&[Ability::Intimidate], &[Color::Red, Color::Green], 2);
    assert!(!can_block(&s, creature(20, P2, 2, 2).color(Color::Black)));
    assert!(can_block(&s, creature(20, P2, 2, 2).color(Color::Green)));
    assert!(can_block(
        &s,
        creature(20, P2, 2, 2).also(CardType::Artifact)
    ));
    assert!(!can_block(&s, creature(20, P2, 2, 2)));
}

#[test]
fn skulk() {
    cr!("702.118b");
    let s = attacker_with(&[Ability::Skulk], &[], 2);
    assert!(can_block(&s, creature(20, P2, 2, 5)));
    assert!(can_block(&s, creature(20, P2, 1, 5)));
    assert!(!can_block(&s, creature(20, P2, 3, 1)));
}

#[test]
fn landwalk_checks_the_defending_players_lands() {
    cr!("702.14c");
    let s = attacker_with(
        &[Ability::Landwalk(Filter::Subtype("Island".into()))],
        &[],
        2,
    );
    assert!(can_block(&s, creature(20, P2, 2, 2)));
    let mut with_island = s.clone();
    add(&mut with_island, [land(30, P2, &["Island"])]);
    assert!(!can_block(&with_island, creature(20, P2, 2, 2)));
    // The attacking player's Island doesn't matter.
    let mut mine = s.clone();
    add(&mut mine, [land(30, P1, &["Island"])]);
    assert!(can_block(&mine, creature(20, P2, 2, 2)));
    // Nonbasic landwalk: "without the specified type or supertype" (702.14c).
    let s = attacker_with(
        &[Ability::Landwalk(Filter::Not(Box::new(Filter::Supertype(
            "Basic".into(),
        ))))],
        &[],
        2,
    );
    let mut basic = s.clone();
    add(&mut basic, [land(30, P2, &["Island"]).sup("Basic")]);
    assert!(can_block(&basic, creature(20, P2, 2, 2)));
    let mut nonbasic = s.clone();
    add(&mut nonbasic, [land(30, P2, &[])]);
    assert!(!can_block(&nonbasic, creature(20, P2, 2, 2)));
}

#[test]
fn protection_stops_blocks_by_creatures_with_the_quality() {
    cr!("702.16f", "702.16j", "702.16k");
    let s = attacker_with(&[Ability::Protection(Filter::Color(Color::Red))], &[], 2);
    assert!(!can_block(&s, creature(20, P2, 2, 2).color(Color::Red)));
    assert!(can_block(&s, creature(20, P2, 2, 2).color(Color::Blue)));
    let everything = attacker_with(&[Ability::Protection(Filter::Any)], &[], 2);
    assert!(!can_block(&everything, creature(20, P2, 2, 2)));
    let from_p2 = attacker_with(&[Ability::Protection(Filter::ControlledBy(P2))], &[], 2);
    assert!(!can_block(&from_p2, creature(20, P2, 2, 2)));
    let from_creatures = attacker_with(
        &[Ability::Protection(Filter::Type(CardType::Creature))],
        &[],
        2,
    );
    assert!(!can_block(&from_creatures, creature(20, P2, 2, 2)));
}

#[test]
fn cant_be_blocked_except_by_and_by() {
    cr!("509.1b");
    let walls = Filter::Subtype("Wall".into());
    let s = attacker_with(&[Ability::CantBeBlockedBy(walls.clone())], &[], 2);
    assert!(!can_block(&s, creature(20, P2, 0, 4).sub("Wall")));
    assert!(can_block(&s, creature(20, P2, 0, 4)));
    let s = attacker_with(&[Ability::CantBeBlockedExceptBy(walls)], &[], 2);
    assert!(can_block(&s, creature(20, P2, 0, 4).sub("Wall")));
    assert!(!can_block(&s, creature(20, P2, 0, 4)));
    let s = attacker_with(&[Ability::CantBeBlocked], &[], 2);
    assert!(!can_block(&s, creature(20, P2, 0, 4)));
    // "can block only creatures with flying"
    let s = attacker_with(&[], &[], 2);
    let only_flyers = creature(20, P2, 1, 1)
        .with(Ability::Flying)
        .with(Ability::CanBlockOnly(Filter::Has("flying".into())));
    assert!(!can_block(&s, only_flyers.clone()));
    let s = attacker_with(&[Ability::Flying], &[], 2);
    assert!(can_block(&s, only_flyers));
}

#[test]
fn counting_restrictions() {
    cr!("509.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5).with(Ability::MinBlockers(3)),
            creature(11, P1, 5, 5).with(Ability::MaxBlockers(1)),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
            creature(22, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(has_violation(
        &check_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])),
        |v| *v
            == Violation::MinBlockers {
                attacker: 10,
                min: 3,
                blockers: 2
            }
    ));
    assert!(legal_block(
        &s,
        &c,
        &block(&[(20, &[10]), (21, &[10]), (22, &[10])])
    ));
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
    assert!(has_violation(
        &check_block(&s, &c, &block(&[(20, &[11]), (21, &[11])])),
        |v| matches!(v, Violation::MaxBlockers { attacker: 11, .. })
    ));
}

#[test]
fn cant_block_alone_and_max_blockers() {
    cr!("506.5", "509.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            creature(20, P2, 1, 1).with(Ability::CantBlockAlone),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    // The other blocker needn't block the same attacker.
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[11])])));
    s.effects.push(Effect::MaxBlockers(1));
    assert!(has_violation(
        &check_block(&s, &c, &block(&[(20, &[10]), (21, &[11])])),
        |v| *v
            == Violation::TooManyBlockers {
                max: 1,
                declared: 2
            }
    ));
}

#[test]
fn block_requirements() {
    cr!("509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2).with(Ability::Flying),
            creature(20, P2, 1, 1).with(Ability::MustBlockIfAble(11)),
            creature(21, P2, 1, 1).with(Ability::BlocksEachCombatIfAble),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    // Neither can block the flyer, so 20's requirement can't be obeyed; 21 must block.
    assert!(!legal_block(&s, &c, &block(&[(21, &[11])])));
    let chk = check_block(&s, &c, &block(&[(21, &[10])]));
    assert!(chk.legal, "{:?}", chk.violations);
    assert_eq!((chk.obeyed, chk.max_obeyable), (1, 1));
    assert!(!legal_block(&s, &c, &block(&[])));
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
}

#[test]
fn block_cost_and_requirements() {
    cr!("509.1c", "509.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(20, P2, 1, 1)
                .with(Ability::BlocksEachCombatIfAble)
                .with(Ability::BlockCost(2.into())),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(legal_block(&s, &c, &block(&[])));
    let mut d = block(&[(20, &[10])]);
    d.max_payable = Some(1);
    let chk = check_block(&s, &c, &d);
    assert_eq!(chk.total_cost, 2);
    assert_eq!(
        chk.violations,
        vec![Violation::CostUnaffordable {
            total: 2,
            max_payable: 1
        }]
    );
}

#[test]
fn no_requirements_no_search() {
    cr!("509.1c");
    // Far more alternatives than the requirement search could enumerate, but nothing to
    // obey.
    let mut s = game();
    let attackers: Vec<ObjectId> = (0..10).map(|i| 100 + i).collect();
    for id in &attackers {
        add(&mut s, [creature(*id, P1, 1, 1)]);
    }
    for i in 0..12 {
        add(
            &mut s,
            [creature(200 + i, P2, 1, 1).with(Ability::CanBlockAnyNumber)],
        );
    }
    let c = combat_after(&s, &attack_p2(&attackers));
    let chk = check_block(&s, &c, &block(&[(200, &attackers)]));
    assert!(chk.legal);
    assert_eq!(chk.max_obeyable, 0);
    // One requirement, and the search is too large.
    s.permanents
        .push(creature(300, P2, 1, 1).with(Ability::BlocksEachCombatIfAble));
    assert!(matches!(
        check_blockers(&s, &c, &block(&[])),
        Err(CombatError::SearchTooLarge { .. })
    ));
}

#[test]
fn battle_attackers_are_blocked_only_by_the_protector() {
    cr!("310.9c", "509.1a", "802.4", "802.4a");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            battle(50, P2, P3, 5),
            creature(20, P2, 1, 1),
            creature(30, P3, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack(&[(10, pm(50)), (11, pl(P2))]));
    let by = |p: PlayerId, b: ObjectId, a: ObjectId| {
        let mut d = block(&[(b, &[a])]);
        d.player = Some(p);
        check_block(&s, &c, &d).legal
    };
    assert!(by(P3, 30, 10));
    assert!(
        !by(P2, 20, 10),
        "the battle's controller isn't its protector"
    );
    assert!(by(P2, 20, 11));
    assert!(!by(P3, 30, 11), "player 3 isn't attacked by 11");
    // Several defending players declare separately.
    assert!(matches!(
        check_blockers(&s, &c, &block(&[])),
        Err(CombatError::InvalidState(_))
    ));
}

#[test]
fn multiplayer_block_legality_ignores_other_players() {
    cr!("802.4b");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Menace),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
            creature(30, P3, 1, 1).with(Ability::BlocksEachCombatIfAble),
        ],
    );
    let c = combat_after(&s, &attack(&[(10, pl(P2))]));
    let mut d = block(&[(20, &[10]), (21, &[10])]);
    d.player = Some(P2);
    // Player 3's creature that blocks if able is irrelevant to player 2's block.
    let chk = check_block(&s, &c, &d);
    assert!(chk.legal);
    assert!(chk.requirements.is_empty());
}

#[test]
fn shared_team_turns_combined_block() {
    cr!("805.10d");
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
            creature(10, P1, 4, 4).with(Ability::Menace),
            creature(30, P3, 1, 1),
            creature(40, P4, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack(&[(10, pl(P3))]));
    // Teammates block together, and their blockers count together for menace.
    assert!(legal_block(&s, &c, &block(&[(30, &[10]), (40, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[(40, &[10])])));
}
