//! Combat damage (CR 510, 506.4, 120.3, 702.2, 702.4, 702.7, 702.15, 702.19).

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

#[test]
fn unblocked_creatures_damage_what_they_attack() {
    cr!("510.1a", "510.1b", "510.2", "120.3a", "120.3c", "120.3h", "306.8", "310.6");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3),
            creature(11, P1, 2, 2),
            creature(12, P1, 4, 4),
            creature(13, P1, 0, 4),
            planeswalker(40, P2, 5),
            battle(50, P1, P2, 6),
        ],
    );
    let c = combat(
        &s,
        &attack(&[(10, pl(P2)), (11, pm(40)), (12, pm(50)), (13, pl(P2))]),
        &block(&[]),
    );
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pl(P2)), 3);
    assert_eq!(dealt(&r, 11, pm(40)), 2);
    assert_eq!(dealt(&r, 12, pm(50)), 4);
    assert_eq!(
        r.no_damage,
        vec![NoDamage {
            source: 13,
            reason: NoDamageReason::NoPower
        }]
    );
    let after = apply_step(&s, &r);
    assert_eq!(after.player(P2).unwrap().life, 17);
    assert_eq!(after.permanent(40).unwrap().loyalty, 3);
    assert_eq!(after.permanent(50).unwrap().defense, 2);
}

#[test]
fn blocker_divides_damage_among_the_attackers_it_blocks() {
    cr!("510.1d", "510.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 2),
            creature(11, P1, 1, 2),
            creature(20, P2, 3, 5).with(Ability::CanBlockAdditional(1)),
        ],
    );
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[(20, &[10, 11])]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    // Active player announces first, then the defending player.
    assert_eq!(r.decisions.len(), 2);
    assert_eq!(r.decisions[0].0.chooser, P1);
    assert_eq!(r.decisions[1].0.chooser, P2);
    let req = &r.decisions[1].0;
    let all = legal_assignments(&s, req, 1000).unwrap();
    assert_eq!(all.len(), 4, "0/3, 1/2, 2/1, 3/0");
    let ok = Assignment::of(&[(20, &[(pm(10), 3)])]);
    let r = run_scripted(&s, &c, DamageStep::Only, vec![Assignment::default(), ok]).unwrap();
    assert_eq!(dealt(&r, 20, pm(10)), 3);
    assert_eq!(dealt(&r, 20, pm(11)), 0);
    // Attackers' forced assignments may be omitted.
    assert_eq!(dealt(&r, 10, pm(20)), 1);
}

#[test]
fn a_blocked_creature_whose_blockers_are_gone_deals_no_damage() {
    cr!("510.1c", "509.1h", "506.4");
    let mut s = game();
    add(&mut s, [creature(10, P1, 3, 3), creature(20, P2, 1, 1)]);
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    s.permanents.retain(|p| p.id != 20);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(r.removed_from_combat.len(), 1);
    assert_eq!(
        r.no_damage,
        vec![NoDamage {
            source: 10,
            reason: NoDamageReason::NoBlockers
        }]
    );
    assert!(r.events.is_empty());

    // The same with a combat written without blocked status (read as "has a blocker"):
    // removing the blocker doesn't make the attacker unblocked.
    let written: Combat = serde_json::from_str(
        r#"{"attackers": [{"id": 10, "target": {"player": 2}}],
            "blockers": [{"id": 20, "blocking": [10]}]}"#,
    )
    .unwrap();
    assert_eq!(written.attackers[0].blocked, None);
    let r = damage_step(&s, &written, DamageStep::Only, &mut FirstLegal).unwrap();
    assert!(r.events.is_empty());
}

#[test]
fn trample_with_no_blockers_left_assigns_all_to_the_player() {
    cr!("702.19d", "509.1h");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::Trample),
            creature(20, P2, 1, 1),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    s.permanents.retain(|p| p.id != 20);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pl(P2)), 3);
}

#[test]
fn removed_planeswalker_leaves_its_attacker_attacking_nothing() {
    ruling!(
        "Divine Verdict",
        "it continues to be an attacking creature through the end of combat step"
    );
    cr!("506.4", "506.4c", "510.1b", "702.19f");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3),
            creature(11, P1, 5, 5).with(Ability::Trample),
            creature(20, P2, 1, 1),
            planeswalker(40, P2, 3),
        ],
    );
    let c = combat(
        &s,
        &attack(&[(10, pm(40)), (11, pm(40))]),
        &block(&[(20, &[11])]),
    );
    s.permanents.retain(|p| p.id != 40);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(r.removed_from_combat[0].id, 40);
    assert!(r.no_damage.contains(&NoDamage {
        source: 10,
        reason: NoDamageReason::NotAttackingAnything
    }));
    // Trample (not over planeswalkers): nothing goes to the defending player.
    let req = &r.decisions[0].0;
    let all = legal_assignments(&s, req, 1000).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].amount(11, pm(20)), 5);
    assert_eq!(dealt_to(&r, pl(P2)), 0);
}

#[test]
fn trample_over_planeswalkers_after_the_planeswalker_leaves() {
    cr!("702.19e");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5).with(Ability::TrampleOverPlaneswalkers),
            creature(11, P1, 4, 4).with(Ability::TrampleOverPlaneswalkers),
            creature(20, P2, 2, 2),
            planeswalker(40, P2, 3),
        ],
    );
    let c = combat(
        &s,
        &attack(&[(10, pm(40)), (11, pm(40))]),
        &block(&[(20, &[10])]),
    );
    s.permanents.retain(|p| p.id != 40);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    // Unblocked: all to the defending player. Blocked: lethal to the blocker first.
    assert_eq!(dealt(&r, 11, pl(P2)), 4);
    assert_eq!(dealt(&r, 10, pm(20)), 2);
    assert_eq!(dealt(&r, 10, pl(P2)), 3);
    let req = &r.decisions[0].0;
    let bad = Assignment::of(&[(10, &[(pm(20), 1), (pl(P2), 4)]), (11, &[(pl(P2), 4)])]);
    assert!(validate(&s, req, &bad).is_err());
}

#[test]
fn trample_over_planeswalkers_unblocked_against_a_planeswalker() {
    cr!("702.19c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 6, 6).with(Ability::TrampleOverPlaneswalkers),
            planeswalker(40, P2, 4),
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(40))]), &block(&[]));
    let req = only_request(&s, &c);
    let all = legal_assignments(&s, &req, 1000).unwrap();
    let mut splits: Vec<(u32, u32)> = all
        .iter()
        .map(|a| (a.amount(10, pm(40)), a.amount(10, pl(P2))))
        .collect();
    splits.sort();
    assert_eq!(splits, vec![(4, 2), (5, 1), (6, 0)]);
}

#[test]
fn trample_counts_damage_already_marked() {
    cr!("702.19b", "120.6");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5).with(Ability::Trample),
            creature(20, P2, 4, 4).damaged(3),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let req = only_request(&s, &c);
    let ok = Assignment::of(&[(10, &[(pm(20), 1), (pl(P2), 4)])]);
    assert!(validate(&s, &req, &ok).is_ok());
    assert_eq!(req.default, ok);
}

#[test]
fn trample_need_not_assign_lethal_but_then_none_to_the_player() {
    cr!("702.19b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5).with(Ability::Trample),
            creature(20, P2, 2, 2),
            creature(21, P2, 2, 2),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (21, &[10])]));
    let req = only_request(&s, &c);
    // All 5 to one blocker is fine.
    assert!(validate(&s, &req, &Assignment::of(&[(10, &[(pm(20), 5)])])).is_ok());
    // But 1 to the player needs 2 to each blocker.
    assert!(validate(
        &s,
        &req,
        &Assignment::of(&[(10, &[(pm(20), 4), (pl(P2), 1)])])
    )
    .is_err());
    assert!(validate(
        &s,
        &req,
        &Assignment::of(&[(10, &[(pm(20), 2), (pm(21), 2), (pl(P2), 1)])])
    )
    .is_ok());
}

#[test]
fn deathtouch_makes_one_damage_lethal_for_trample() {
    cr!("702.2c", "702.19b", "702.2b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5)
                .with(Ability::Trample)
                .with(Ability::Deathtouch),
            creature(20, P2, 4, 4),
            creature(21, P2, 4, 4),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (21, &[10])]));
    let req = only_request(&s, &c);
    assert_eq!(
        req.default,
        Assignment::of(&[(10, &[(pm(20), 1), (pm(21), 1), (pl(P2), 3)])])
    );
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    let after = apply_step(&s, &r);
    assert!(after.permanent(20).unwrap().deathtouch_damage);
    assert!(after.permanent(21).unwrap().deathtouch_damage);
    assert!(r
        .events
        .iter()
        .filter(|e| e.source == 10)
        .all(|e| e.deathtouch));
    assert!(r
        .events
        .iter()
        .filter(|e| e.source != 10)
        .all(|e| !e.deathtouch));
    // Each blocker needs its own deathtouch damage before any goes to the player.
    assert!(validate(
        &s,
        &req,
        &Assignment::of(&[(10, &[(pm(20), 1), (pl(P2), 4)])])
    )
    .is_err());
}

#[test]
fn first_strike_step_and_who_deals_damage_when() {
    cr!("510.4", "702.7b", "702.4b", "506.1");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::FirstStrike),
            creature(11, P1, 2, 2).with(Ability::DoubleStrike),
            creature(12, P1, 2, 2),
            creature(20, P2, 1, 5),
        ],
    );
    let c = combat(&s, &attack_p2(&[10, 11, 12]), &block(&[(20, &[12])]));
    assert!(has_first_strike_step(&s, &c));
    assert_eq!(participants(&s, &c, &DamageStep::FirstStrike), vec![10, 11]);
    let second = DamageStep::Second {
        had_first_strike: vec![10, 11],
    };
    assert_eq!(participants(&s, &c, &second), vec![11, 12, 20]);
    let mut policy = FirstLegal;
    let out = run_combat_damage(&s, &c, &mut policy, &mut destroy_lethal).unwrap();
    assert_eq!(out.steps.len(), 2);
    assert_eq!(dealt_to(&out.steps[0], pl(P2)), 4);
    assert_eq!(dealt_to(&out.steps[1], pl(P2)), 2);
    assert_eq!(out.state.player(P2).unwrap().life, 14);

    // No first strike anywhere: a single step.
    let mut plain = game();
    add(&mut plain, [creature(10, P1, 2, 2)]);
    let c = combat(&plain, &attack_p2(&[10]), &block(&[]));
    assert!(!has_first_strike_step(&plain, &c));
    // A blocking first striker also makes a first-strike step.
    let mut blk = game();
    add(
        &mut blk,
        [
            creature(10, P1, 2, 2),
            creature(20, P2, 1, 1).with(Ability::FirstStrike),
        ],
    );
    let c = combat(&blk, &attack_p2(&[10]), &block(&[(20, &[10])]));
    assert!(has_first_strike_step(&blk, &c));
}

#[test]
fn first_strike_kills_before_regular_damage() {
    cr!("510.4", "702.7b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::FirstStrike),
            creature(20, P2, 3, 2),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let out = run_combat_damage(&s, &c, &mut FirstLegal, &mut destroy_lethal).unwrap();
    assert_eq!(dealt(&out.steps[0], 10, pm(20)), 2);
    assert!(out.steps[1].events.is_empty());
    assert_eq!(out.steps[1].removed_from_combat[0].id, 20);
    assert_eq!(out.state.permanent(10).unwrap().damage, 0);
}

#[test]
fn gaining_or_losing_strikes_between_steps() {
    cr!("702.4c", "702.4d", "702.7c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1).with(Ability::DoubleStrike),
            creature(11, P1, 1, 1).with(Ability::FirstStrike),
            creature(12, P1, 1, 1).with(Ability::FirstStrike),
            creature(13, P1, 1, 1),
        ],
    );
    let c = combat(&s, &attack_p2(&[10, 11, 12, 13]), &block(&[]));
    let first = participants(&s, &c, &DamageStep::FirstStrike);
    assert_eq!(first, vec![10, 11, 12]);
    // After the first step: 10 loses double strike, 11 gains double strike, 12 loses
    // first strike, 13 gains first strike.
    let mut s2 = s.clone();
    s2.permanent_mut(10).unwrap().abilities.clear();
    s2.permanent_mut(11)
        .unwrap()
        .abilities
        .push(Ability::DoubleStrike);
    s2.permanent_mut(12).unwrap().abilities.clear();
    s2.permanent_mut(13)
        .unwrap()
        .abilities
        .push(Ability::FirstStrike);
    let second = participants(
        &s2,
        &c,
        &DamageStep::Second {
            had_first_strike: first,
        },
    );
    assert_eq!(second, vec![11, 13]);
}

#[test]
fn damage_results_by_kind() {
    cr!("120.3b", "120.3d", "120.3e", "702.90b", "702.90c", "702.80a");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Infect),
            creature(11, P1, 2, 4).with(Ability::Wither),
            creature(12, P1, 3, 3),
            creature(13, P1, 1, 3).with(Ability::Infect),
            creature(20, P2, 1, 5),
            creature(21, P2, 1, 5),
            creature(22, P2, 1, 5),
        ],
    );
    let c = combat(
        &s,
        &attack_p2(&[10, 11, 12, 13]),
        &block(&[(20, &[11]), (21, &[12]), (22, &[13])]),
    );
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    let results = |src: ObjectId| -> Vec<DamageResult> {
        r.events
            .iter()
            .filter(|e| e.source == src)
            .flat_map(|e| e.results.clone())
            .collect()
    };
    assert_eq!(
        results(10),
        vec![DamageResult::PoisonFromInfect {
            player: P2,
            amount: 2
        }]
    );
    assert_eq!(
        results(11),
        vec![DamageResult::MinusCounters {
            permanent: 20,
            amount: 2
        }]
    );
    assert_eq!(
        results(12),
        vec![DamageResult::DamageMarked {
            permanent: 21,
            amount: 3
        }]
    );
    assert_eq!(
        results(13),
        vec![DamageResult::MinusCounters {
            permanent: 22,
            amount: 1
        }]
    );
    let after = apply_step(&s, &r);
    assert_eq!(after.player(P2).unwrap().poison, 2);
    assert_eq!(after.player(P2).unwrap().life, 20);
    assert_eq!(
        (
            after.permanent(20).unwrap().power,
            after.permanent(20).unwrap().toughness
        ),
        (-1, 3)
    );
    assert_eq!(after.permanent(21).unwrap().damage, 3);
    assert_eq!(
        (
            after.permanent(22).unwrap().toughness,
            after.permanent(22).unwrap().damage
        ),
        (4, 0)
    );
}

#[test]
fn lifelink_from_one_source_is_one_event() {
    cr!("702.15b", "120.3f");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5)
                .with(Ability::Lifelink)
                .with(Ability::Trample),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (21, &[10])]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(r.events.iter().filter(|e| e.source == 10).count(), 3);
    assert_eq!(
        r.life_gained,
        vec![LifeGain {
            source: 10,
            player: P1,
            amount: 5
        }]
    );
}

#[test]
fn removal_from_combat() {
    ruling!(
        "Divine Verdict",
        "it continues to be a blocking creature through the end of combat step"
    );
    cr!("506.4", "506.4a", "506.4b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            creature(12, P1, 2, 2),
            creature(20, P2, 2, 2),
        ],
    );
    let c = combat(&s, &attack_p2(&[10, 11, 12]), &block(&[(20, &[10])]));
    // 10 stops being a creature; 11 changes controller; 12 gets tapped and "can't attack".
    s.permanent_mut(10).unwrap().types = vec![CardType::Artifact];
    s.permanent_mut(11).unwrap().controller = P2;
    s.permanent_mut(12).unwrap().tapped = true;
    s.permanent_mut(12)
        .unwrap()
        .abilities
        .push(Ability::CantAttack);
    let (n, removed) = c.normalized(&s);
    let ids: Vec<ObjectId> = removed.iter().map(|r| r.id).collect();
    assert_eq!(ids, vec![10, 11]);
    assert!(n.is_attacking(12));
    // 20 is still a blocking creature, though what it blocked left combat.
    assert_eq!(n.blocker(20).map(|b| b.blocking.len()), Some(0));
    // The blocker of a removed attacker blocks nothing and deals no damage.
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert!(r.no_damage.contains(&NoDamage {
        source: 20,
        reason: NoDamageReason::BlockingNothing
    }));
    assert_eq!(dealt(&r, 12, pl(P2)), 2);
}

#[test]
fn scripted_policy_errors() {
    cr!("510.1e");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (21, &[10])]));
    // Out of answers.
    assert!(matches!(
        run_scripted(&s, &c, DamageStep::Only, vec![]),
        Err(CombatError::PolicyFailed(_))
    ));
    // Too little damage assigned.
    let short = Assignment::of(&[(10, &[(pm(20), 2)])]);
    assert!(matches!(
        run_scripted(&s, &c, DamageStep::Only, vec![short]),
        Err(CombatError::IllegalAnswer { decision: 0, .. })
    ));
    // Damage to the player without trample.
    let player = Assignment::of(&[(10, &[(pm(20), 1), (pm(21), 1), (pl(P2), 1)])]);
    assert!(run_scripted(&s, &c, DamageStep::Only, vec![player]).is_err());
    // A creature that isn't the decision's.
    let stranger = Assignment::of(&[(10, &[(pm(20), 3)]), (20, &[(pm(10), 1)])]);
    assert!(run_scripted(&s, &c, DamageStep::Only, vec![stranger]).is_err());
    // A legal answer, then the defending player's blockers (forced) by fallback.
    let mut p = Scripted::assignments([Assignment::of(&[(10, &[(pm(21), 3)])])]);
    p.fallback_to_first_legal = true;
    let r = damage_step(&s, &c, DamageStep::Only, &mut p).unwrap();
    assert_eq!(dealt(&r, 10, pm(21)), 3);
    assert_eq!(p.asked.len(), 2);
}

#[test]
fn assigns_damage_equal_to_toughness() {
    cr!("510.1a");
    let mut s = game();
    add(
        &mut s,
        [creature(10, P1, 0, 5).with(Ability::AssignsDamageEqualToToughness)],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pl(P2)), 5);
}

#[test]
fn trample_over_planeswalkers_attacking_a_removed_battle() {
    cr!("506.4c", "702.19e", "510.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5).with(Ability::TrampleOverPlaneswalkers),
            battle(50, P1, P2, 3),
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(50))]), &block(&[]));
    // The battle leaves: 702.19e is only about planeswalkers, so no damage at all.
    s.permanents.retain(|p| p.id != 50);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert!(r.events.is_empty());
    assert_eq!(
        r.no_damage,
        vec![NoDamage {
            source: 10,
            reason: NoDamageReason::NotAttackingAnything
        }]
    );
}

#[test]
fn loyalty_and_defense_dont_go_below_zero() {
    cr!("120.3c", "120.3h", "306.5c", "310.4c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5),
            creature(11, P1, 4, 4),
            planeswalker(40, P2, 3),
            battle(50, P1, P2, 2),
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(40)), (11, pm(50))]), &block(&[]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pm(40)), 5);
    let after = apply_step(&s, &r);
    // Loyalty and defense are numbers of counters: all of them are removed, no more.
    assert_eq!(after.permanent(40).unwrap().loyalty, 0);
    assert_eq!(after.permanent(50).unwrap().defense, 0);
}

#[test]
fn shared_team_turns_teams_announce_together() {
    cr!("805.10f", "510.1e", "702.19b");
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    for (i, t) in [1, 1, 2, 2].iter().enumerate() {
        s.players[i].team = Some(*t);
    }
    s.options.shared_team_turns = true;
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::Trample),
            creature(11, P2, 2, 2),
            creature(30, P3, 2, 2).with(Ability::CanBlockAdditional(1)),
            creature(31, P4, 1, 1),
        ],
    );
    let c = combat(
        &s,
        &attack(&[(10, pl(P3)), (11, pl(P3))]),
        &block(&[(30, &[10, 11]), (31, &[11])]),
    );
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    // One announcement per team: the active team's, then the defending team's.
    let players: Vec<Vec<PlayerId>> = r.decisions.iter().map(|d| d.0.players.clone()).collect();
    assert_eq!(players, vec![vec![P1, P2], vec![P3, P4]]);
    // The team's assignment is checked as a whole: the trampler relies on the damage the
    // teammate's creature assigns to the shared blocker.
    let team = Assignment::of(&[(10, &[(pl(P3), 3)]), (11, &[(pm(30), 2)])]);
    let blocks = Assignment::of(&[(30, &[(pm(10), 2)])]);
    let r = run_scripted(&s, &c, DamageStep::Only, vec![team, blocks]);
    let r = r.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(dealt(&r, 10, pl(P3)), 3);
    // Without the teammate's damage the blocker isn't assigned lethal damage.
    let short = Assignment::of(&[(10, &[(pl(P3), 3)]), (11, &[(pm(31), 2)])]);
    assert!(matches!(
        run_scripted(&s, &c, DamageStep::Only, vec![short]),
        Err(CombatError::IllegalAnswer { decision: 0, .. })
    ));
}

// ---- found by the differential harness (nversion-combat-2) ----

/// 800.4e: combat damage isn't assigned to a player who has left the game (not among the
/// state's players); the creature attacking them assigns none.
#[test]
fn no_combat_damage_to_a_player_who_left_the_game() {
    cr!("800.4e");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 3, 3).with(Ability::Trample),
            creature(30, P3, 1, 1),
        ],
    );
    let c = combat(
        &s,
        &attack(&[(10, pl(P2)), (11, pl(P3))]),
        &BlockDeclaration {
            player: Some(P3),
            blockers: vec![DeclaredBlocker {
                creature: 30,
                attackers: vec![11],
            }],
            max_payable: None,
            resources: vec![],
        },
    );
    // P2 leaves the game: 10 assigns nothing. Then P3 leaves too, with its blocker: 11's
    // trample can't reach P3, so it assigns nothing either.
    s.players.retain(|p| p.id != P2);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert!(r.no_damage.contains(&NoDamage {
        source: 10,
        reason: NoDamageReason::PlayerLeftTheGame
    }));
    assert_eq!(dealt_to(&r, pl(P2)), 0);
    assert_eq!(dealt(&r, 11, pm(30)), 1);
    assert_eq!(dealt(&r, 11, pl(P3)), 2);
    s.players.retain(|p| p.id != P3);
    s.permanents.retain(|p| p.id != 30);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert!(r.events.is_empty());
    assert!(r.no_damage.contains(&NoDamage {
        source: 11,
        reason: NoDamageReason::NoBlockers
    }));
}

/// 510.1b, 506.4c: a creature that may assign its damage "as though it weren't blocked"
/// while it attacks nothing (its planeswalker left) may choose that and assign none.
#[test]
fn as_though_unblocked_while_attacking_nothing_assigns_no_damage() {
    cr!("510.1b", "506.4c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4).with(Ability::MayAssignAsThoughUnblocked),
            creature(20, P2, 1, 1),
            planeswalker(40, P2, 3),
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(40))]), &block(&[(20, &[10])]));
    s.permanents.retain(|p| p.id != 40);
    let req = only_request(&s, &c);
    let o = &req.sources[0];
    assert!(o.as_though_unblocked.is_none() && o.as_though_unblocked_assigns_nothing);
    assert!(!o.forced());
    // Both answers are legal: all to the blocker, or none as though unblocked.
    let all = legal_assignments(&s, &req, 1000).unwrap();
    assert_eq!(all.len(), 2);
    let nothing = Assignment {
        sources: vec![SourceAssignment {
            source: 10,
            as_though_unblocked: true,
            damage: vec![],
        }],
    };
    // (The blocker's own damage is the second decision, forced.)
    let r = run_scripted(
        &s,
        &c,
        DamageStep::Only,
        vec![nothing, Assignment::default()],
    )
    .unwrap();
    assert_eq!(dealt(&r, 10, pm(20)), 0);
    assert_eq!(dealt(&r, 20, pm(10)), 1);
    // It can't assign damage to something as though unblocked.
    let wrong = Assignment {
        sources: vec![SourceAssignment {
            source: 10,
            as_though_unblocked: true,
            damage: vec![DamageAmount {
                to: pl(P2),
                amount: 4,
            }],
        }],
    };
    assert!(run_scripted(&s, &c, DamageStep::Only, vec![wrong, Assignment::default()]).is_err());
}

/// 702.19b–c: a creature planeswalker that blocks the trampler attacking it is one
/// recipient, listed once.
#[test]
fn an_attacked_planeswalker_blocking_its_attacker_is_one_recipient() {
    cr!("702.19b", "702.19c");
    let mut s = game();
    let mut pw = planeswalker(40, P2, 2);
    pw.types.push(CardType::Creature);
    pw.power = 1;
    pw.toughness = 3;
    add(
        &mut s,
        [
            creature(10, P1, 6, 6).with(Ability::TrampleOverPlaneswalkers),
            pw,
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(40))]), &block(&[(40, &[10])]));
    let req = only_request(&s, &c);
    let o = req.sources.iter().find(|o| o.source == 10).unwrap();
    assert_eq!(o.recipients, vec![pm(40), pl(P2)]);
    // It needs the greater of lethal damage (3) and its loyalty (2) before its controller.
    let ok = Assignment::of(&[(10, &[(pm(40), 3), (pl(P2), 3)])]);
    assert!(validate(&s, &req, &ok).is_ok());
    let short = Assignment::of(&[(10, &[(pm(40), 2), (pl(P2), 4)])]);
    assert!(validate(&s, &req, &short).is_err());
}

/// 510.1c: "You may have this creature assign its combat damage as though it weren't
/// blocked" is a choice even when no creatures block it any more: declining it, it assigns
/// no combat damage.
#[test]
fn as_though_unblocked_with_no_blockers_left_is_still_a_choice() {
    cr!("510.1c");
    ruling!(
        "Thorn Elemental",
        "you choose whether you want to assign all damage to blocking creatures, or if you want to assign all of it to the player or planeswalker this creature is attacking"
    );
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 7, 7).with(Ability::MayAssignAsThoughUnblocked),
            creature(20, P2, 1, 1),
        ],
    );
    let c = combat(&s, &attack(&[(10, pl(P2))]), &block(&[(20, &[10])]));
    s.permanents.retain(|p| p.id != 20);
    let req = only_request(&s, &c);
    let all = legal_assignments(&s, &req, 1000).unwrap();
    assert_eq!(all.len(), 2);
    let decline = Assignment {
        sources: vec![SourceAssignment {
            source: 10,
            as_though_unblocked: false,
            damage: vec![],
        }],
    };
    let r = run_scripted(&s, &c, DamageStep::Only, vec![decline]).unwrap();
    assert!(r.events.is_empty());
    let r = run_scripted(
        &s,
        &c,
        DamageStep::Only,
        vec![Assignment {
            sources: vec![SourceAssignment {
                source: 10,
                as_though_unblocked: true,
                damage: vec![DamageAmount {
                    to: pl(P2),
                    amount: 7,
                }],
            }],
        }],
    )
    .unwrap();
    assert_eq!(dealt_to(&r, pl(P2)), 7);
}
