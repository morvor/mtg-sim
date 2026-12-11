//! Card rulings about combat, each card modeled in the reference's terms from its Oracle
//! text.

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

// ---------------------------------------------------------------- requirements

/// Lure: "All creatures able to block enchanted creature do so."
#[test]
fn lure() {
    ruling!("Lure", "any creature that's tapped or affected by a spell or ability that says it can't block doesn't block");
    ruling!("Lure", "If there's a cost associated with having the creature block, no player is forced to pay that cost");
    ruling!(
        "Lure",
        "Lure doesn't give any creatures the ability to block the target creature"
    );
    cr!("509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AllAbleMustBlock),
            creature(11, P1, 2, 2),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1).tapped(),
            creature(22, P2, 1, 1).with(Ability::CantBlock),
            creature(23, P2, 1, 1).with(Ability::BlockCost(1)),
            creature(24, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    // Only the able, free creatures must block the lured creature.
    let chk = check_block(&s, &c, &block(&[(20, &[10]), (24, &[10])]));
    assert!(chk.legal, "{:?}", chk.violations);
    assert_eq!(chk.max_obeyable, 2);
    assert!(!legal_block(&s, &c, &block(&[(20, &[10]), (24, &[11])])));
    // Paying the cost to block with 23 is allowed but not required.
    assert!(legal_block(
        &s,
        &c,
        &block(&[(20, &[10]), (23, &[10]), (24, &[10])])
    ));
    // "It doesn't block if that cost isn't paid": once it's paid, 23 is able to block the
    // lured creature, so it can't block the other attacker instead.
    let escape = check_block(&s, &c, &block(&[(20, &[10]), (23, &[11]), (24, &[10])]));
    assert!(has_violation(&escape, |v| matches!(
        v,
        Violation::BlockRequirementsNotMaximized {
            obeyed: 2,
            max: 3,
            ..
        }
    )));
    // Lure doesn't let a creature block a flyer it couldn't otherwise block.
    s.permanent_mut(10).unwrap().abilities.push(Ability::Flying);
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[])));
}

/// Gaea's Protector: "This creature must be blocked if able."
#[test]
fn gaeas_protector() {
    ruling!(
        "Gaea's Protector",
        "Only one creature is required to block Gaea's Protector"
    );
    ruling!(
        "Gaea's Protector",
        "If each creature the defending player controls can't block for any reason"
    );
    ruling!(
        "Gaea's Protector",
        "The defending player, not you, chooses which creature blocks"
    );
    cr!("509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 2).with(Ability::MustBeBlockedIfAble),
            creature(11, P1, 2, 2),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(21, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(21, &[10]), (20, &[11])])));
    assert!(legal_block(&s, &c, &block(&[(21, &[10]), (20, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[])));
    assert!(!legal_block(&s, &c, &block(&[(20, &[11])])));
    // All potential blockers tapped: it isn't blocked.
    for id in [20, 21] {
        s.permanent_mut(id).unwrap().tapped = true;
    }
    assert!(legal_block(&s, &c, &block(&[])));
    // A cost to block: not forced.
    for id in [20, 21] {
        s.permanent_mut(id).unwrap().tapped = false;
    }
    s.effects.push(Effect::BlockCost { amount: 1 });
    assert!(legal_block(&s, &c, &block(&[])));
}

/// Goldenhide Ox / Satyr Piper: "target creature must be blocked this turn if able".
#[test]
fn several_creatures_that_must_be_blocked() {
    ruling!(
        "Goldenhide Ox",
        "the defending player must assign at least one blocker to each of them if possible"
    );
    ruling!(
        "Satyr Piper",
        "the greatest number of those attacking creatures are blocked"
    );
    cr!("509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::MustBeBlockedIfAble),
            creature(11, P1, 2, 2).with(Ability::MustBeBlockedIfAble),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[11])])));
}

/// Crashing Boars: "defending player chooses an untapped creature they control. That
/// creature blocks this creature this turn if able."
#[test]
fn crashing_boars() {
    ruling!("Crashing Boars", "If the chosen creature is not still untapped at the time blockers are declared, it does not have to block.");
    cr!("509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4),
            creature(20, P2, 1, 1).with(Ability::MustBlockIfAble(10)),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(!legal_block(&s, &c, &block(&[])));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    s.permanent_mut(20).unwrap().tapped = true;
    assert!(legal_block(&s, &c, &block(&[])));
}

/// Archangel of Tithes: attack tax while untapped, block tax while attacking.
#[test]
fn archangel_of_tithes() {
    ruling!(
        "Archangel of Tithes",
        "your opponents can choose to not attack with a creature that must attack if able"
    );
    cr!("508.1d", "509.1c", "508.1h", "509.1d");
    // Untapped Archangel (player 2's): attacking player 2 or their planeswalkers costs {1}.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            planeswalker(40, P2, 3),
            creature(20, P2, 3, 5).with(Ability::Flying),
        ],
    );
    s.effects.push(Effect::AttackCost {
        player: P2,
        planeswalkers: true,
        amount: 1,
    });
    assert!(legal_attack(&s, &attack_p2(&[])));
    let mut paid = attack(&[(10, pm(40))]);
    paid.max_payable = Some(1);
    let chk = check_attack(&s, &paid);
    assert!(chk.legal);
    assert_eq!(chk.total_cost, 1);
    // Attacking Archangel (player 1's): creatures can't block unless their controller pays.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 5).with(Ability::Flying),
            creature(20, P2, 2, 2)
                .with(Ability::Flying)
                .with(Ability::BlocksEachCombatIfAble),
        ],
    );
    s.effects.push(Effect::BlockCost { amount: 1 });
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(legal_block(&s, &c, &block(&[])));
    assert_eq!(check_block(&s, &c, &block(&[(20, &[10])])).total_cost, 1);
}

// ---------------------------------------------------------------- attack restrictions

/// Master of Cruelties: "This creature can only attack alone."
#[test]
fn master_of_cruelties_attacks_alone() {
    ruling!(
        "Master of Cruelties",
        "Master of Cruelties isn't forced to attack, but if it does, it must do so alone."
    );
    cr!("508.1c", "508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 4)
                .with(Ability::FirstStrike)
                .with(Ability::Deathtouch)
                .with(Ability::CanOnlyAttackAlone),
            creature(11, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            creature(12, P1, 2, 2),
        ],
    );
    assert!(legal_attack(&s, &attack_p2(&[11])));
    assert!(legal_attack(&s, &attack_p2(&[11, 12])));
    assert!(has_violation(
        &check_attack(&s, &attack_p2(&[10, 11])),
        |v| *v == Violation::CanOnlyAttackAlone { creature: 10 }
    ));
    assert!(!legal_attack(&s, &attack_p2(&[10])));
    s.permanents.retain(|p| p.id != 11);
    assert!(legal_attack(&s, &attack_p2(&[10])));
    assert!(legal_attack(&s, &attack_p2(&[])));
}

/// Master of Cruelties: another creature put onto the battlefield attacking; Master
/// "assigns no combat damage this combat" after its trigger.
#[test]
fn master_of_cruelties_and_a_creature_entering_attacking() {
    ruling!(
        "Master of Cruelties",
        "another creature entering the battlefield attacking will have no effect on it"
    );
    ruling!(
        "Master of Cruelties",
        "Assigning no combat damage isn't the same as preventing that damage."
    );
    cr!("506.4a", "510.1b");
    let mut s = game();
    add(
        &mut s,
        [creature(10, P1, 1, 4)
            .with(Ability::FirstStrike)
            .with(Ability::Deathtouch)
            .with(Ability::CanOnlyAttackAlone)],
    );
    let mut c = combat(&s, &attack_p2(&[10]), &block(&[]));
    // A creature enters attacking after blockers are declared (unblocked, 508.4d).
    add(&mut s, [creature(11, P1, 3, 3)]);
    c.attackers.push(CombatAttacker {
        id: 11,
        target: Some(pl(P2)),
        original_target: None,
        attacked_planeswalker: None,
        defending_player: None,
        target_controller: None,
        blocked: Some(false),
        controller: None,
    });
    let (n, removed) = c.normalized(&s);
    assert!(removed.is_empty());
    assert!(n.is_attacking(10));
    // Master's trigger resolved: it assigns no combat damage; the other deals its damage.
    s.permanent_mut(10)
        .unwrap()
        .abilities
        .push(Ability::AssignsNoCombatDamage);
    let out = run_combat_damage(&s, &c, &mut FirstLegal, &mut destroy_lethal).unwrap();
    let all: Vec<&DamageEvent> = out.steps.iter().flat_map(|r| r.events.iter()).collect();
    assert_eq!(all.len(), 1);
    assert_eq!((all[0].source, all[0].amount), (11, 3));
    assert!(out.steps[0].no_damage.contains(&NoDamage {
        source: 10,
        reason: NoDamageReason::AssignsNoCombatDamage
    }));
}

/// Raging Kronch / Mogg Flunkies / Jackal Familiar: "can't attack alone".
#[test]
fn cant_attack_alone_rulings() {
    ruling!(
        "Raging Kronch",
        "its controller must attack with it and another creature if able"
    );
    ruling!(
        "Raging Kronch",
        "If you control more than one creature that can't attack alone, they can attack together"
    );
    ruling!(
        "Mogg Flunkies",
        "other attacking creatures don't have to attack the same player, planeswalker, or battle"
    );
    ruling!(
        "Mogg Flunkies",
        "other blocking creatures don't have to block the same creature"
    );
    ruling!("Jackal Familiar", "unless at least one other creature is also declared as an attacker at that time (either by you or your Two-Headed Giant teammate)");
    cr!("506.5", "508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 3)
                .named("Raging Kronch")
                .with(Ability::CantAttackAlone)
                .with(Ability::AttacksEachCombatIfAble),
            creature(11, P1, 2, 2),
            planeswalker(40, P2, 3),
        ],
    );
    // Must attack with it and another creature.
    let none = check_attack(&s, &attack_p2(&[]));
    assert!(has_violation(&none, |v| matches!(
        v,
        Violation::AttackRequirementsNotMaximized { witness, .. } if witness.len() == 2
    )));
    assert!(!legal_attack(&s, &attack_p2(&[10])));
    // The other creature may attack the planeswalker.
    assert!(legal_attack(&s, &attack(&[(10, pl(P2)), (11, pm(40))])));
    // Two creatures that can't attack alone attack together.
    s.permanent_mut(11)
        .unwrap()
        .abilities
        .push(Ability::CantAttackAlone);
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));

    // Mogg Flunkies blocks with another creature blocking a different attacker.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            creature(20, P2, 3, 3)
                .named("Mogg Flunkies")
                .with(Ability::CantAttackAlone)
                .with(Ability::CantBlockAlone),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[11])])));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));

    // Jackal Familiar attacks with its Two-Headed Giant teammate's creature.
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    for (i, t) in [1, 1, 2, 2].iter().enumerate() {
        s.players[i].team = Some(*t);
    }
    s.options.shared_team_turns = true;
    add(
        &mut s,
        [
            creature(10, P1, 2, 2)
                .named("Jackal Familiar")
                .with(Ability::CantAttackAlone),
            creature(11, P2, 2, 2),
        ],
    );
    assert!(legal_attack(&s, &attack(&[(10, pl(P3)), (11, pl(P4))])));
    assert!(!legal_attack(&s, &attack(&[(10, pl(P3))])));
}

/// Propaganda / Ghostly Prison: "Creatures can't attack you unless their controller pays
/// {2} for each creature they control that's attacking you."
#[test]
fn propaganda_and_ghostly_prison() {
    ruling!(
        "Propaganda",
        "If there is more than one Propaganda on the battlefield, the cost is cumulative."
    );
    ruling!(
        "Propaganda",
        "a creature that can't attack you can still attack a planeswalker you control"
    );
    ruling!(
        "Ghostly Prison",
        "a creature that can't attack you can still attack a planeswalker you control"
    );
    cr!("508.1h");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            planeswalker(40, P2, 3),
        ],
    );
    let prison = Effect::AttackCost {
        player: P2,
        planeswalkers: false,
        amount: 2,
    };
    s.effects = vec![prison.clone(), prison];
    assert_eq!(check_attack(&s, &attack_p2(&[10, 11])).total_cost, 8);
    assert_eq!(
        check_attack(&s, &attack(&[(10, pl(P2)), (11, pm(40))])).total_cost,
        4
    );
    assert_eq!(check_attack(&s, &attack(&[(10, pm(40))])).total_cost, 0);
    let mut broke = attack_p2(&[10]);
    broke.max_payable = Some(3);
    assert!(!legal_attack(&s, &broke));
}

/// Ghostly Prison / Propaganda in Two-Headed Giant: each creature pays once.
#[test]
fn propaganda_two_headed_giant() {
    ruling!(
        "Propaganda",
        "In the Two-Headed Giant format, you still only have to pay once per creature."
    );
    ruling!(
        "Ghostly Prison",
        "In the Two-Headed Giant format, you still only have to pay once per creature."
    );
    cr!("805.10b", "508.1h");
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    for (i, t) in [1, 1, 2, 2].iter().enumerate() {
        s.players[i].team = Some(*t);
    }
    s.options.shared_team_turns = true;
    add(&mut s, [creature(10, P1, 2, 2), creature(11, P2, 2, 2)]);
    // Both defending players control a Ghostly Prison.
    for p in [P3, P4] {
        s.effects.push(Effect::AttackCost {
            player: p,
            planeswalkers: false,
            amount: 2,
        });
    }
    assert_eq!(
        check_attack(&s, &attack(&[(10, pl(P3)), (11, pl(P4))])).total_cost,
        4
    );
}

/// Crawlspace: "No more than two creatures can attack you each combat."
#[test]
fn crawlspace() {
    ruling!("Crawlspace", "Your opponents can still attack planeswalkers you control with any number of creatures each combat.");
    cr!("508.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1),
            creature(11, P1, 1, 1),
            creature(12, P1, 1, 1),
            creature(13, P1, 1, 1),
            planeswalker(40, P2, 5),
        ],
    );
    s.effects
        .push(Effect::MaxAttackersAgainst { player: P2, max: 2 });
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));
    assert!(has_violation(
        &check_attack(&s, &attack_p2(&[10, 11, 12])),
        |v| *v
            == Violation::TooManyAttackersAgainst {
                player: P2,
                max: 2,
                declared: 3
            }
    ));
    assert!(legal_attack(
        &s,
        &attack(&[(10, pl(P2)), (11, pl(P2)), (12, pm(40)), (13, pm(40))])
    ));
}

/// Silent Arbiter: "No more than one creature can attack each combat. No more than one
/// creature can block each combat." (no rulings; the 508.1d example covers the attack half)
#[test]
fn silent_arbiter_blocks() {
    cr!("509.1b", "509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            creature(20, P2, 1, 1).with(Ability::BlocksEachCombatIfAble),
            creature(21, P2, 1, 1).with(Ability::BlocksEachCombatIfAble),
            perm(30, P2, &[CardType::Artifact, CardType::Creature]),
        ],
    );
    s.effects.push(Effect::MaxAttackers(1));
    s.effects.push(Effect::MaxBlockers(1));
    assert!(!legal_attack(&s, &attack_p2(&[10, 11])));
    let c = combat_after(&s, &attack_p2(&[10]));
    // Only one of the two "blocks if able" creatures can block.
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(21, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[])));
}

/// Ensnaring Bridge: "Creatures with power greater than the number of cards in your hand
/// can't attack." (modeled as a can't-attack effect with the hand size as the bound)
#[test]
fn ensnaring_bridge() {
    ruling!("Ensnaring Bridge", "Once a creature has legally attacked, changing its power or the number of cards in your hand won't remove it from combat.");
    cr!("506.4a", "508.1c");
    let mut s = game();
    add(&mut s, [creature(10, P1, 2, 2), creature(11, P1, 3, 3)]);
    s.effects
        .push(Effect::CantAttack(Filter::PowerGreaterThan(2)));
    assert!(legal_attack(&s, &attack_p2(&[10])));
    assert!(!legal_attack(&s, &attack_p2(&[11])));
    let c = combat(&s, &attack_p2(&[10]), &block(&[]));
    // The hand shrinks and the creature grows: still attacking, still deals damage.
    s.effects = vec![Effect::CantAttack(Filter::PowerGreaterThan(0))];
    s.permanent_mut(10).unwrap().power = 5;
    let (n, removed) = c.normalized(&s);
    assert!(removed.is_empty() && n.is_attacking(10));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pl(P2)), 5);
}

// ---------------------------------------------------------------- block restrictions

/// Tromokratis: "can't be blocked unless all creatures defending player controls block it."
#[test]
fn tromokratis() {
    ruling!(
        "Tromokratis",
        "The defending player may block Tromokratis with each creature they control."
    );
    cr!("509.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 8, 8).with(Ability::CantBeBlockedUnlessAllBlock),
            creature(11, P1, 2, 2),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
    assert!(has_violation(
        &check_block(&s, &c, &block(&[(20, &[10]), (21, &[11])])),
        |v| *v
            == Violation::NotAllCreaturesBlock {
                attacker: 10,
                missing: vec![21]
            }
    ));
    // One of them tapped: it can't be blocked at all.
    s.permanent_mut(21).unwrap().tapped = true;
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
}

/// Two-Headed Sliver / Goblin War Drums: menace granted by several sources is redundant;
/// menace with "can't be blocked by more than one creature" means unblockable.
#[test]
fn menace_rulings() {
    ruling!(
        "Two-Headed Sliver",
        "Multiple instances of menace on the same creature are redundant."
    );
    ruling!("Goblin War Drums", "Multiple War Drums are not cumulative.");
    ruling!("Goblin War Drums", "none of your creatures can be blocked");
    ruling!("Full Steam Ahead", "A creature with menace and \u{201c}This creature can't be blocked by more than one creature\u{201d} can't be blocked at all.");
    cr!("702.111b", "702.111c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2)
                .sub("Sliver")
                .with(Ability::Menace)
                .with(Ability::Menace),
            creature(11, P1, 3, 3)
                .with(Ability::Menace)
                .with(Ability::MaxBlockers(1)),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
            creature(22, P2, 1, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[(20, &[10]), (21, &[10])])));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    for blocks in [
        vec![(20, vec![11])],
        vec![(20, vec![11]), (21, vec![11])],
        vec![(20, vec![11]), (21, vec![11]), (22, vec![11])],
    ] {
        let pairs: Vec<(ObjectId, &[ObjectId])> =
            blocks.iter().map(|(b, a)| (*b, a.as_slice())).collect();
        assert!(!legal_block(&s, &c, &block(&pairs)));
    }
}

/// Gilt-Leaf Winnower / Thraben Foulbloods: menace matters only as blockers are declared.
#[test]
fn menace_after_blocks() {
    ruling!(
        "Gilt-Leaf Winnower",
        "removing one or more of those blockers from combat won't change or undo that block"
    );
    ruling!("Thraben Foulbloods", "Causing Thraben Foulbloods to gain menace after blockers are chosen won't cause it to become unblocked.");
    cr!("509.1h", "509.1b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 3).with(Ability::Menace),
            creature(11, P1, 3, 2),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
            creature(22, P2, 1, 1),
        ],
    );
    let c = combat(
        &s,
        &attack_p2(&[10, 11]),
        &block(&[(20, &[10]), (21, &[10]), (22, &[11])]),
    );
    // One blocker leaves; the other still blocks the menace creature.
    s.permanents.retain(|p| p.id != 21);
    // Foulbloods gains menace after being blocked by one creature.
    s.permanent_mut(11).unwrap().abilities.push(Ability::Menace);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pm(20)), 4);
    assert_eq!(dealt(&r, 11, pm(22)), 3);
    assert_eq!(dealt_to(&r, pl(P2)), 0);
}

/// Guul Draz Vampire / Farbog Revenant / Wei Strike Force / Merfolk Spy: evasion rulings.
#[test]
fn evasion_rulings() {
    ruling!(
        "Guul Draz Vampire",
        "Intimidate looks at the current colors of a creature that has it."
    );
    ruling!("Farbog Revenant", "use the actual value (which may be negative) to determine whether it can block or be blocked");
    ruling!(
        "Wei Strike Force",
        "horsemanship doesn't interact with flying or reach"
    );
    ruling!("Merfolk Spy", "Islandwalk cares about lands with the land type Island, not necessarily lands named Island.");
    cr!("702.13b", "702.118b", "702.31b", "702.14c");
    // Intimidate with the attacker's current color.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 2)
                .color(Color::White)
                .with(Ability::Intimidate),
            creature(20, P2, 1, 1).color(Color::Black),
            creature(21, P2, 1, 1).color(Color::White),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(21, &[10])])));
    // Skulk with negative power.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, -1, 3).with(Ability::Skulk),
            creature(20, P2, 0, 1),
            creature(21, P2, -2, 1),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    assert!(legal_block(&s, &c, &block(&[(21, &[10])])));
    // Horsemanship ignores reach and flying.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 1).with(Ability::Horsemanship),
            creature(20, P2, 1, 1)
                .with(Ability::Reach)
                .with(Ability::Flying),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    // Islandwalk sees the land type, not the name.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1).with(Ability::Landwalk(Filter::Subtype("Island".into()))),
            creature(20, P2, 1, 1),
            land(30, P2, &["Forest", "Island"]).named("Breeding Pool?"),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(!legal_block(&s, &c, &block(&[(20, &[10])])));
    s.permanent_mut(30).unwrap().subtypes = vec![];
    s.permanent_mut(30).unwrap().name = "Island".into();
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
}

/// Odric, Master Tactician: "you choose which creatures block this combat and how those
/// creatures block." The choice moves; the legality checks don't.
#[test]
fn odric_master_tactician() {
    ruling!(
        "Odric, Master Tactician",
        "All blocking declarations must still be legal."
    );
    ruling!("Odric, Master Tactician", "If that player decides to not pay that cost, you must propose a new set of blocking creatures.");
    ruling!(
        "Odric, Master Tactician",
        "You can decide that a creature won't block."
    );
    cr!("509.1b", "509.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 4).with(Ability::FirstStrike),
            creature(11, P1, 2, 2).with(Ability::Flying),
            creature(12, P1, 2, 2),
            creature(13, P1, 2, 2),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1).with(Ability::BlockCost(1)),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11, 12, 13]));
    // The attacking player's proposal can't make a creature block a flyer it can't block.
    assert!(!legal_block(&s, &c, &block(&[(20, &[11])])));
    assert!(legal_block(&s, &c, &block(&[])));
    // A proposal whose cost the blocker's controller won't pay can't be declared.
    let mut d = block(&[(21, &[12])]);
    d.max_payable = Some(0);
    assert!(!legal_block(&s, &c, &d));
}

/// Guardian of the Gateless / Palace Guard / Hundred-Handed One / Brave the Sands:
/// blocking more than one creature.
#[test]
fn blocking_several_creatures() {
    ruling!("Brave the Sands", "The last ability is cumulative.");
    cr!("509.1a");
    let mut s = game();
    for i in 0..5 {
        add(&mut s, [creature(10 + i, P1, 1, 1).with(Ability::Flying)]);
    }
    add(
        &mut s,
        [
            creature(20, P2, 3, 3)
                .named("Guardian of the Gateless")
                .with(Ability::Flying)
                .with(Ability::CanBlockAnyNumber),
            // Monstrous Hundred-Handed One.
            creature(21, P2, 6, 8)
                .with(Ability::Vigilance)
                .with(Ability::Reach)
                .with(Ability::CanBlockAdditional(99)),
            creature(22, P2, 1, 4)
                .named("Palace Guard")
                .with(Ability::CanBlockAnyNumber),
            // A creature under two Brave the Sands.
            creature(23, P2, 2, 2)
                .with(Ability::Flying)
                .with(Ability::CanBlockAdditional(1))
                .with(Ability::CanBlockAdditional(1)),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11, 12, 13, 14]));
    let all = [10, 11, 12, 13, 14];
    assert!(legal_block(&s, &c, &block(&[(20, &all)])));
    assert!(legal_block(&s, &c, &block(&[(21, &all)])));
    // Palace Guard can block any number, but not flyers.
    assert!(!legal_block(&s, &c, &block(&[(22, &all)])));
    assert!(legal_block(&s, &c, &block(&[(23, &[10, 11, 12])])));
    assert!(!legal_block(&s, &c, &block(&[(23, &[10, 11, 12, 13])])));
    // Mammoth Spider-style reach: a reach creature blocks a flyer.
    let mut s2 = game();
    add(
        &mut s2,
        [
            creature(10, P1, 2, 2).with(Ability::Flying),
            creature(20, P2, 3, 5)
                .named("Mammoth Spider")
                .with(Ability::Reach),
        ],
    );
    let c2 = combat_after(&s2, &attack_p2(&[10]));
    assert!(legal_block(&s2, &c2, &block(&[(20, &[10])])));
}

/// Invasion of Azgol (a Siege): its controller may attack it; only its protector's
/// creatures block creatures attacking it.
#[test]
fn siege_battles() {
    ruling!("Invasion of Azgol // Ashen Reaper", "A battle can be attacked by all players other than its protector. Notably, this means a Siege's controller can attack it.");
    ruling!("Invasion of Azgol // Ashen Reaper", "Only creatures controlled by a battle's protector can block creatures that are attacking that battle.");
    ruling!(
        "Invasion of Azgol // Ashen Reaper",
        "Damage dealt to a battle causes that many defense counters to be removed from it."
    );
    cr!("310.9b", "310.9c", "310.6");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 3, 3),
            battle(50, P1, P2, 5).named("Invasion of Azgol"),
            creature(20, P2, 1, 1),
            creature(30, P3, 1, 1),
        ],
    );
    assert!(legal_attack(&s, &attack(&[(10, pm(50))])));
    let c = combat_after(&s, &attack(&[(10, pm(50))]));
    assert_eq!(c.defending_player(&s, 10), Some(P2));
    let mut by2 = block(&[(20, &[10])]);
    by2.player = Some(P2);
    assert!(legal_block(&s, &c, &by2));
    let mut by3 = block(&[(30, &[10])]);
    by3.player = Some(P3);
    assert!(!legal_block(&s, &c, &by3));
    // Player 2 can't attack it on their own turn.
    let mut t = s.clone();
    t.active_player = P2;
    add(&mut t, [creature(21, P2, 1, 1)]);
    assert!(!legal_attack(&t, &attack(&[(21, pm(50))])));
    // Damage to it removes defense counters.
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(
        r.events[0].results,
        vec![DamageResult::DefenseRemoved {
            permanent: 50,
            amount: 3
        }]
    );
}

/// Invasion of Azgol: a battle being attacked leaves combat if it stops being a battle or
/// its controller changes; its attackers keep attacking, attacking nothing.
#[test]
fn battle_removed_from_combat() {
    ruling!("Invasion of Azgol // Ashen Reaper", "If a battle that's being attacked somehow stops being a battle, it is removed from combat. Similarly, if its controller changes in the middle of combat, it is removed from combat.");
    cr!("506.4", "506.4c", "510.1b");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 3, 3),
            creature(11, P1, 2, 2),
            battle(50, P1, P2, 5).named("Invasion of Azgol"),
            battle(51, P3, P2, 5),
            planeswalker(40, P2, 4),
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(50)), (11, pm(51))]), &block(&[]));
    // Another player gains control of the Siege; its protector stays player 2.
    let mut stolen = s.clone();
    stolen.permanent_mut(50).unwrap().controller = P3;
    let (n, removed) = c.normalized(&stolen);
    assert_eq!(
        removed,
        vec![Removal {
            id: 50,
            reason: "its controller changed".into()
        }]
    );
    assert!(n.is_attacking(10));
    assert_eq!(n.attacker(10).unwrap().target, None);
    let r = damage_step(&stolen, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt_to(&r, pm(50)), 0);
    assert_eq!(dealt(&r, 11, pm(51)), 2);
    // The other battle stops being a battle (it's still a permanent).
    let mut changed = s.clone();
    changed.permanent_mut(51).unwrap().types = vec![CardType::Enchantment];
    let (_, removed) = c.normalized(&changed);
    assert_eq!(removed.iter().map(|r| r.id).collect::<Vec<_>>(), vec![51]);
    // A planeswalker's controller change also removes it.
    let c = combat(&s, &attack(&[(10, pm(40))]), &block(&[]));
    let mut pw = s.clone();
    pw.permanent_mut(40).unwrap().controller = P3;
    let (_, removed) = c.normalized(&pw);
    assert_eq!(removed.iter().map(|r| r.id).collect::<Vec<_>>(), vec![40]);
}

// ---------------------------------------------------------------- damage

/// Mirri the Cursed: "Flying, first strike, haste".
#[test]
fn mirri_the_cursed() {
    ruling!("Mirri the Cursed", "Mirri will deal combat damage to that creature, then get a +1/+1 counter, then (if the other creature survived) Mirri will be dealt combat damage.");
    cr!("510.4", "702.7b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 2)
                .with(Ability::Flying)
                .with(Ability::FirstStrike)
                .with(Ability::Haste),
            creature(20, P2, 2, 4).with(Ability::Reach),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let out = run_combat_damage(
        &s,
        &c,
        &mut FirstLegal,
        &mut |st: &mut State, _c: &mut Combat| {
            // Mirri's trigger resolves between the steps.
            let m = st.permanent_mut(10).unwrap();
            m.power += 1;
            m.toughness += 1;
        },
    )
    .unwrap();
    assert_eq!(out.steps[0].events.len(), 1);
    assert_eq!(dealt(&out.steps[0], 10, pm(20)), 3);
    assert_eq!(out.steps[1].events.len(), 1);
    assert_eq!(dealt(&out.steps[1], 20, pm(10)), 2);
    // Survives with its counter: 2 damage on a 4/3.
    let m = out.state.permanent(10).unwrap();
    assert!(m.damage < m.toughness);
}

/// Kor Blademaster / Kwende: losing double strike after the first step; first strike and
/// double strike together.
#[test]
fn double_strike_rulings() {
    ruling!("Kor Blademaster", "If a creature loses double strike after assigning damage in the first strike combat damage step");
    ruling!("Kwende, Pride of Femeref", "A creature with first strike and double strike deals combat damage the same as a creature with double strike.");
    cr!("702.4c", "702.4b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::DoubleStrike),
            creature(11, P1, 2, 2)
                .with(Ability::FirstStrike)
                .with(Ability::DoubleStrike),
        ],
    );
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[]));
    let out = run_combat_damage(
        &s,
        &c,
        &mut FirstLegal,
        &mut |st: &mut State, _c: &mut Combat| {
            st.permanent_mut(10).unwrap().abilities.clear();
        },
    )
    .unwrap();
    assert_eq!(out.steps.len(), 2);
    assert_eq!(dealt(&out.steps[0], 10, pl(P2)), 2);
    assert_eq!(dealt(&out.steps[0], 11, pl(P2)), 2);
    assert_eq!(dealt(&out.steps[1], 10, pl(P2)), 0);
    assert_eq!(dealt(&out.steps[1], 11, pl(P2)), 2);
}

/// Domri Rade / Temur Battle Rage: double strike and trample.
#[test]
fn double_strike_and_trample() {
    ruling!("Domri Rade", "the combat damage it assigned during the first combat damage step will be considered when determining how much damage can trample through");
    ruling!("Temur Battle Rage", "all of its normal combat damage is assigned to the player, planeswalker, or battle that creature's attacking");
    cr!("702.19b", "702.19d", "702.4b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3)
                .with(Ability::DoubleStrike)
                .with(Ability::Trample),
            creature(20, P2, 1, 5),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let mut p = Scripted::assignments([
        // First-strike step: only the double striker assigns.
        Assignment::of(&[(10, &[(pm(20), 3)])]),
        // Second step: 3 already marked on the 5-toughness blocker; 2 more is lethal.
        Assignment::of(&[(10, &[(pm(20), 2), (pl(P2), 1)])]),
        // The blocker's forced assignment.
        Assignment::default(),
    ]);
    let out = run_combat_damage(&s, &c, &mut p, &mut destroy_lethal).unwrap();
    assert_eq!(dealt(&out.steps[1], 10, pl(P2)), 1);
    // ...and 1 to the blocker plus 2 to the player would not have been legal.
    let req = &out.steps[1].decisions[0].0;
    assert!(validate(
        &s_after_first(&s, &out),
        req,
        &Assignment::of(&[(10, &[(pm(20), 1), (pl(P2), 2)])])
    )
    .is_err());

    // The first strike damage destroys the blocker: all the rest goes to the player.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3)
                .with(Ability::DoubleStrike)
                .with(Ability::Trample),
            creature(20, P2, 1, 2),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let mut p = Scripted::assignments([Assignment::of(&[(10, &[(pm(20), 3)])])]);
    p.fallback_to_first_legal = true;
    let out = run_combat_damage(&s, &c, &mut p, &mut destroy_lethal).unwrap();
    let req = &out.steps[1].decisions[0].0;
    assert_eq!(req.sources[0].recipients, vec![pl(P2)]);
    assert_eq!(dealt(&out.steps[1], 10, pl(P2)), 3);
}

/// The state the second step was evaluated in (after the first step's damage).
fn s_after_first(s: &State, out: &CombatDamage) -> State {
    apply_step(s, &out.steps[0])
}

/// Zacama: nonlethal damage already dealt to blockers counts for trample.
#[test]
fn zacama_damage_already_marked() {
    ruling!("Zacama, Primal Calamity", "If the blocking creatures are dealt nonlethal damage, that damage is considered when assigning trample damage.");
    cr!("702.19b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 9, 9)
                .with(Ability::Reach)
                .with(Ability::Vigilance)
                .with(Ability::Trample),
            creature(20, P2, 5, 5),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    // Zacama's ability dealt 3 damage to the blocker.
    s.permanent_mut(20).unwrap().damage = 3;
    let req = only_request(&s, &c);
    assert!(validate(
        &s,
        &req,
        &Assignment::of(&[(10, &[(pm(20), 2), (pl(P2), 7)])])
    )
    .is_ok());
    assert!(validate(
        &s,
        &req,
        &Assignment::of(&[(10, &[(pm(20), 1), (pl(P2), 8)])])
    )
    .is_err());
}

/// Rules Lawyer: a 0-toughness blocker of a trampler.
#[test]
fn rules_lawyer_zero_toughness_blocker() {
    ruling!("Rules Lawyer", "If it blocks an attacking creature with trample, treat its toughness as 0 when determining how to assign combat damage.");
    cr!("702.19b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4).with(Ability::Trample),
            creature(20, P2, 1, 0),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let req = only_request(&s, &c);
    assert!(validate(&s, &req, &Assignment::of(&[(10, &[(pl(P2), 4)])])).is_ok());
    assert_eq!(req.default, Assignment::of(&[(10, &[(pl(P2), 4)])]));
}

/// Fog Bank: its prevention isn't considered while assigning trample damage.
#[test]
fn fog_bank_and_trample() {
    ruling!(
        "Fog Bank",
        "that creature's controller must assign 2 of that creature's combat damage to Fog Bank"
    );
    cr!("702.19b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5).with(Ability::Trample),
            creature(20, P2, 0, 2)
                .sub("Wall")
                .with(Ability::Defender)
                .with(Ability::Flying),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let req = only_request(&s, &c);
    let mut to_wall: Vec<u32> = legal_assignments(&s, &req, 100)
        .unwrap()
        .iter()
        .map(|a| a.amount(10, pm(20)))
        .collect();
    to_wall.sort();
    assert_eq!(to_wall, vec![2, 3, 4, 5]);
}

/// Divine Verdict / Engulfing Slagwurm: destroying the blocker leaves the attacker blocked.
#[test]
fn destroyed_blocker_leaves_attacker_blocked() {
    ruling!("Divine Verdict", "Destroying a blocking creature won't cause any of the creatures it was blocking to become unblocked.");
    ruling!("Engulfing Slagwurm", "won't deal combat damage to the player or planeswalker it's attacking unless it somehow gains trample");
    cr!("509.1h", "510.1c", "702.19d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 7, 7),
            creature(11, P1, 4, 4).with(Ability::Trample),
            creature(20, P2, 2, 2),
            creature(21, P2, 2, 2),
        ],
    );
    let c = combat(
        &s,
        &attack_p2(&[10, 11]),
        &block(&[(20, &[10]), (21, &[11])]),
    );
    s.permanents.retain(|p| p.id != 20 && p.id != 21);
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pl(P2)), 0);
    assert_eq!(dealt(&r, 11, pl(P2)), 4);
}

/// Choking Vines: "X target attacking creatures become blocked."
#[test]
fn choking_vines_and_trample() {
    ruling!("Choking Vines", "Since the creature with trample has no blocker to assign damage to, all the damage will be assigned to the defending player.");
    cr!("702.19d", "509.1h");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::Trample),
            creature(11, P1, 3, 3),
        ],
    );
    let mut c = combat(&s, &attack_p2(&[10, 11]), &block(&[]));
    for a in &mut c.attackers {
        a.blocked = Some(true);
    }
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pl(P2)), 3);
    assert_eq!(dealt(&r, 11, pl(P2)), 0);
}

/// Thrasta, Tempest's Roar: trample over planeswalkers.
#[test]
fn thrasta_trample_over_planeswalkers() {
    ruling!("Thrasta, Tempest's Roar", "you could have Thrasta assign 3 combat damage to the blocking creature, 2 combat damage to the planeswalker, and 2 combat damage to the defending player");
    ruling!("Thrasta, Tempest's Roar", "Thrasta can assign 5 damage to the defending planeswalker and 2 damage to the defending player");
    ruling!(
        "Thrasta, Tempest's Roar",
        "Deathtouch does not cause damage dealt to a planeswalker to be lethal."
    );
    cr!("702.19c");
    let thrasta = || {
        creature(10, P1, 7, 7)
            .with(Ability::Trample)
            .with(Ability::Haste)
            .with(Ability::TrampleOverPlaneswalkers)
    };
    // Blocked by a 3/3 while attacking a two-loyalty planeswalker.
    let mut s = game();
    add(
        &mut s,
        [thrasta(), creature(20, P2, 3, 3), planeswalker(40, P2, 2)],
    );
    let c = combat(&s, &attack(&[(10, pm(40))]), &block(&[(20, &[10])]));
    let req = only_request(&s, &c);
    let ok = Assignment::of(&[(10, &[(pm(20), 3), (pm(40), 2), (pl(P2), 2)])]);
    assert!(validate(&s, &req, &ok).is_ok());
    assert_eq!(req.default, ok);
    assert!(validate(
        &s,
        &req,
        &Assignment::of(&[(10, &[(pm(20), 3), (pm(40), 1), (pl(P2), 3)])])
    )
    .is_err());
    // With a 2/2 Bear Cub, unblocked, against seven loyalty.
    let mut s = game();
    add(
        &mut s,
        [
            thrasta(),
            creature(11, P1, 2, 2).named("Bear Cub"),
            planeswalker(40, P2, 7),
        ],
    );
    let c = combat(&s, &attack(&[(10, pm(40)), (11, pm(40))]), &block(&[]));
    let req = only_request(&s, &c);
    let ok = Assignment::of(&[(10, &[(pm(40), 5), (pl(P2), 2)]), (11, &[(pm(40), 2)])]);
    assert!(validate(&s, &req, &ok).is_ok());
    // With deathtouch, 1 damage to the planeswalker isn't enough.
    let mut s = game();
    add(
        &mut s,
        [thrasta().with(Ability::Deathtouch), planeswalker(40, P2, 4)],
    );
    let c = combat(&s, &attack(&[(10, pm(40))]), &block(&[]));
    let req = only_request(&s, &c);
    assert!(validate(
        &s,
        &req,
        &Assignment::of(&[(10, &[(pm(40), 1), (pl(P2), 6)])])
    )
    .is_err());
    assert!(validate(
        &s,
        &req,
        &Assignment::of(&[(10, &[(pm(40), 4), (pl(P2), 3)])])
    )
    .is_ok());
}

/// Archangel of Thune: one lifelink creature dealing damage to several recipients gains
/// life once.
#[test]
fn archangel_of_thune_lifelink_events() {
    ruling!("Archangel of Thune", "if a single creature you control with lifelink deals combat damage to multiple creatures, players, and/or planeswalkers at the same time");
    cr!("702.15e", "702.15b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 4)
                .with(Ability::Flying)
                .with(Ability::Lifelink)
                .with(Ability::CanBlockAdditional(1)),
            creature(20, P2, 1, 1),
            creature(21, P2, 1, 1),
        ],
    );
    s.active_player = P2;
    let c = combat(
        &s,
        &attack(&[(20, pl(P1)), (21, pl(P1))]),
        &block(&[(10, &[20, 21])]),
    );
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(r.events.iter().filter(|e| e.source == 10).count(), 2);
    assert_eq!(
        r.life_gained,
        vec![LifeGain {
            source: 10,
            player: P1,
            amount: 3
        }]
    );
}

// ---------------------------------------------------------------- banding

/// Benalish Hero: "Banding".
#[test]
fn benalish_hero_banding() {
    ruling!("Benalish Hero", "A maximum of one nonbanding creature can join an attacking band no matter how many creatures with banding are in it.");
    ruling!(
        "Benalish Hero",
        "Creatures in the same band must all attack the same player or planeswalker."
    );
    ruling!(
        "Benalish Hero",
        "Blocking any creature in a band blocks the entire band."
    );
    ruling!("Benalish Hero", "If a creature in combat has banding, its controller assigns damage for creatures blocking or blocked by it.");
    cr!("702.22c", "702.22d", "702.22h", "702.22j", "702.22k");
    let hero = |id| {
        creature(id, P1, 1, 1)
            .named("Benalish Hero")
            .with(Ability::Banding)
    };
    let mut s = game();
    add(
        &mut s,
        [
            hero(10),
            hero(11),
            creature(12, P1, 3, 3),
            creature(13, P1, 3, 3),
            planeswalker(40, P2, 3),
            creature(20, P2, 4, 4),
        ],
    );
    let band = |pairs: &[(ObjectId, Target)]| {
        let mut a = attack(pairs);
        a.bands = vec![pairs.iter().map(|(c, _)| *c).collect()];
        a
    };
    assert!(legal_attack(
        &s,
        &band(&[(10, pl(P2)), (11, pl(P2)), (12, pl(P2))])
    ));
    assert!(!legal_attack(
        &s,
        &band(&[(10, pl(P2)), (11, pl(P2)), (12, pl(P2)), (13, pl(P2))])
    ));
    assert!(!legal_attack(&s, &band(&[(10, pl(P2)), (12, pm(40))])));
    let a = band(&[(10, pl(P2)), (12, pl(P2))]);
    let c = combat(&s, &a, &block(&[(20, &[12])]));
    assert_eq!(c.blockers_of(10), vec![20]);
    // The attacking player assigns the blocker's damage: all 4 to the Hero.
    let r = run_scripted(
        &s,
        &c,
        DamageStep::Only,
        vec![Assignment::of(&[(20, &[(pm(10), 4)])])],
    )
    .unwrap();
    assert_eq!(r.decisions.len(), 1);
    assert_eq!(dealt(&r, 20, pm(10)), 4);
    assert_eq!(dealt(&r, 20, pm(12)), 0);

    // A blocking Hero: its controller assigns the damage of the creature it blocks, and
    // may put all of it on the Hero's fellow blocker.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5),
            creature(20, P2, 1, 1)
                .named("Benalish Hero")
                .with(Ability::Banding),
            creature(21, P2, 2, 2),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10]), (21, &[10])]));
    let req = only_request(&s, &c);
    assert_eq!(req.chooser, P2);
    let attacker = req.sources.iter().find(|o| o.source == 10).unwrap();
    assert_eq!(attacker.chooser, P2);
    let r = run_scripted(
        &s,
        &c,
        DamageStep::Only,
        vec![Assignment::of(&[
            (10, &[(pm(21), 5)]),
            (20, &[(pm(10), 1)]),
            (21, &[(pm(10), 2)]),
        ])],
    )
    .unwrap();
    assert_eq!(dealt(&r, 10, pm(20)), 0);
    assert_eq!(dealt(&r, 10, pm(21)), 5);
}

/// Shelkin Brownie: "Target creature loses all 'bands with other' abilities".
#[test]
fn shelkin_brownie() {
    ruling!("Shelkin Brownie", "Can only remove");
    cr!("702.22b", "702.22c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 1, 1)
                .sub("Wolf")
                .with(Ability::Banding)
                .with(Ability::BandsWithOther(Filter::Subtype("Wolf".into()))),
            creature(11, P1, 2, 2).sub("Wolf"),
            creature(12, P1, 2, 2).sub("Wolf"),
        ],
    );
    let band = |s: &State, ids: &[ObjectId]| {
        let mut a = attack_p2(ids);
        a.bands = vec![ids.to_vec()];
        legal_attack(s, &a)
    };
    // "Bands with other Wolves" lets it band with any number of Wolves.
    assert!(band(&s, &[10, 11, 12]));
    // The Brownie's ability resolves: the creature loses "bands with other" only...
    s.permanent_mut(10)
        .unwrap()
        .abilities
        .retain(|a| !matches!(a, Ability::BandsWithOther(_)));
    assert!(!band(&s, &[10, 11, 12]));
    // ...and keeps banding: it still bands with one creature without banding.
    assert!(band(&s, &[10, 11]));
}

/// Banding Sliver: band members don't share abilities; a blocking creature with banding
/// takes over the assignment of the attacker it blocks along with other creatures.
#[test]
fn banding_sliver() {
    ruling!("Banding Sliver", "Banding Sliver can be blocked by a creature without flying, and this causes the blocking creature to also block the creature with flying.");
    ruling!(
        "Banding Sliver",
        "While blocking, a creature with banding can block along with any number of creatures."
    );
    cr!("702.22g", "702.22h", "702.22j");
    let sliver = |id, controller| {
        creature(id, controller, 3, 3)
            .named("Banding Sliver")
            .sub("Sliver")
            .with(Ability::Banding)
    };
    let mut s = game();
    add(
        &mut s,
        [
            sliver(10, P1),
            creature(11, P1, 2, 2).with(Ability::Flying),
            creature(20, P2, 2, 4),
        ],
    );
    let mut a = attack_p2(&[10, 11]);
    a.bands = vec![vec![10, 11]];
    let c = combat_after(&s, &a);
    // The Sliver doesn't get flying from its band, so 20 can block it...
    assert!(!legal_block(&s, &c, &block(&[(20, &[11])])));
    let b = block(&[(20, &[10])]);
    assert!(legal_block(&s, &c, &b));
    // ...and that blocks the flyer too.
    let mut c = c;
    c.add_blocks(&s, &b).unwrap();
    assert_eq!(c.blockers_of(11), vec![20]);

    // A blocking Sliver with two other blockers: the defending player assigns.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 6, 6).with(Ability::Trample),
            sliver(20, P2),
            creature(21, P2, 1, 1),
            creature(22, P2, 1, 1),
        ],
    );
    let c = combat(
        &s,
        &attack_p2(&[10]),
        &block(&[(20, &[10]), (21, &[10]), (22, &[10])]),
    );
    let req = only_request(&s, &c);
    assert_eq!(req.chooser, P2);
    let attacker = req.sources.iter().find(|o| o.source == 10).unwrap();
    assert_eq!(attacker.chooser, P2);
    assert_eq!(attacker.recipients, vec![pm(20), pm(21), pm(22)]);
}

/// Thorn Elemental: "You may have this creature assign its combat damage as though it
/// weren't blocked." Against banding, the defending player decides.
#[test]
fn thorn_elemental() {
    ruling!("Thorn Elemental", "If blocked by a creature with banding, the defending player decides whether or not the damage is assigned");
    ruling!(
        "Thorn Elemental",
        "You can't split the damage assignment between them."
    );
    cr!("702.22j", "510.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 7, 7).with(Ability::MayAssignAsThoughUnblocked),
            creature(20, P2, 1, 1),
        ],
    );
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let req = only_request(&s, &c);
    assert_eq!(req.chooser, P1);
    let all = legal_assignments(&s, &req, 100).unwrap();
    assert_eq!(all.len(), 2);
    let through = Assignment {
        sources: vec![SourceAssignment {
            source: 10,
            as_though_unblocked: true,
            damage: vec![DamageAmount {
                to: pl(P2),
                amount: 7,
            }],
        }],
    };
    // All of it as though unblocked, or all of it to the blocker: never split.
    let split = Assignment {
        sources: vec![SourceAssignment {
            source: 10,
            as_though_unblocked: true,
            damage: vec![
                DamageAmount {
                    to: pl(P2),
                    amount: 6,
                },
                DamageAmount {
                    to: pm(20),
                    amount: 1,
                },
            ],
        }],
    };
    assert!(validate(&s, &req, &split).is_err());
    let r = run_scripted(&s, &c, DamageStep::Only, vec![through.clone()]);
    // The blocker's own (forced) damage is the defending player's decision.
    let mut p = Scripted::assignments([through.clone()]);
    p.fallback_to_first_legal = true;
    let r2 = damage_step(&s, &c, DamageStep::Only, &mut p).unwrap();
    assert!(
        r.is_err(),
        "the defending player's decision needs an answer too"
    );
    assert_eq!(dealt(&r2, 10, pl(P2)), 7);
    // Blocked by a banding creature: the defending player chooses.
    s.permanent_mut(20)
        .unwrap()
        .abilities
        .push(Ability::Banding);
    let req = only_request(&s, &c);
    assert_eq!(req.chooser, P2);
    let all = legal_assignments(&s, &req, 100).unwrap();
    assert!(all.contains(&Assignment {
        sources: vec![
            SourceAssignment {
                source: 10,
                as_though_unblocked: false,
                damage: vec![DamageAmount {
                    to: pm(20),
                    amount: 7
                }]
            },
            SourceAssignment {
                source: 20,
                as_though_unblocked: false,
                damage: vec![DamageAmount {
                    to: pm(10),
                    amount: 1
                }]
            }
        ]
    }));
}
