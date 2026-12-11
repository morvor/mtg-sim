//! Attack requirements about a specific player or permanent (508.1d): "attacks [player] if
//! able", goad (701.15), "attacks a player other than [X] if able", and "[player] must
//! attack [you or a planeswalker you control] with at least one creature".

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

fn violates_requirements(c: &DeclarationCheck) -> bool {
    has_violation(c, |v| {
        matches!(v, Violation::AttackRequirementsNotMaximized { .. })
    })
}

/// Alluring Siren: "{T}: Target creature an opponent controls attacks you this turn if
/// able." Attacking the Siren's controller's planeswalker doesn't obey it.
#[test]
fn alluring_siren() {
    ruling!(
        "Alluring Siren",
        "If the targeted creature would be able to attack either you or a planeswalker you control, it must attack you, not the planeswalker."
    );
    ruling!(
        "Alluring Siren",
        "If there’s a cost associated with having that creature attack, its controller isn’t forced to pay that cost"
    );
    cr!("508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksIfAble(Targets::Player(P2))),
            creature(11, P1, 2, 2),
            planeswalker(40, P2, 3),
        ],
    );
    assert!(legal_attack(&s, &attack(&[(10, pl(P2))])));
    assert!(legal_attack(&s, &attack(&[(10, pl(P2)), (11, pm(40))])));
    let pw = check_attack(&s, &attack(&[(10, pm(40))]));
    assert!(violates_requirements(&pw));
    assert_eq!(pw.requirements.len(), 1);
    assert!(!pw.requirements[0].obeyed);
    assert!(violates_requirements(&check_attack(&s, &attack(&[]))));
    // A cost to attack the player: not attacking is legal, and so is attacking the
    // planeswalker (no cost the requirement could make it pay).
    s.effects.push(Effect::AttackCost {
        player: P2,
        planeswalkers: false,
        amount: 2,
    });
    assert!(legal_attack(&s, &attack(&[])));
    assert!(legal_attack(&s, &attack(&[(10, pm(40))])));
}

/// Dulcet Sirens: "Target creature attacks target opponent this turn if able." In a
/// multiplayer game, when it can't attack that opponent it may attack another one or not at
/// all.
#[test]
fn dulcet_sirens() {
    ruling!(
        "Dulcet Sirens",
        "If the creature can’t attack the player for one of the above reasons but it can still attack elsewhere, its controller may choose to have it attack another player, attack a planeswalker, or not attack at all."
    );
    ruling!(
        "Dulcet Sirens",
        "The target creature must attack the target opponent if able, not a planeswalker controlled by that player."
    );
    cr!("508.1d", "802.3a");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksIfAble(Targets::Player(P3))),
            planeswalker(40, P3, 3),
        ],
    );
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));
    for d in [
        attack(&[]),
        attack(&[(10, pl(P2))]),
        attack(&[(10, pm(40))]),
    ] {
        assert!(violates_requirements(&check_attack(&s, &d)), "{d:?}");
    }
    // Player 3 out of reach (a restriction on attacking that player): anything goes.
    s.permanent_mut(10)
        .unwrap()
        .abilities
        .push(Ability::CantAttackTargets(Targets::Player(P3)));
    for d in [
        attack(&[]),
        attack(&[(10, pl(P2))]),
        attack(&[(10, pm(40))]),
    ] {
        assert!(legal_attack(&s, &d), "{d:?}");
    }
}

/// Territorial Hellkite: "This creature attacks that player this combat if able." A cost to
/// attack that player excuses it; a cost to attack at all, once paid, doesn't let it attack
/// someone else (reading 1).
#[test]
fn territorial_hellkite() {
    ruling!(
        "Territorial Hellkite",
        "If there's a cost associated with attacking the chosen player, it's free to attack any other player or planeswalker or to not attack."
    );
    ruling!(
        "Territorial Hellkite",
        "But if there's a cost associated with Territorial Hellkite attacking at all, Territorial Hellkite has to attack the chosen player or not attack."
    );
    ruling!(
        "Territorial Hellkite",
        "Territorial Hellkite must attack the chosen player if able, not a planeswalker that player controls."
    );
    cr!("508.1d", "508.1h");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [creature(10, P1, 6, 5)
            .with(Ability::Flying)
            .with(Ability::AttacksIfAble(Targets::Player(P3)))],
    );
    s.effects.push(Effect::AttackCost {
        player: P3,
        planeswalkers: false,
        amount: 2,
    });
    assert!(legal_attack(&s, &attack(&[])));
    assert!(legal_attack(&s, &attack(&[(10, pl(P2))])));
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));

    let mut s = multiplayer(3);
    add(
        &mut s,
        [creature(10, P1, 6, 5)
            .with(Ability::AttacksIfAble(Targets::Player(P3)))
            .with(Ability::AttackCost(1))],
    );
    assert!(legal_attack(&s, &attack(&[])));
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));
    assert!(violates_requirements(&check_attack(
        &s,
        &attack(&[(10, pl(P2))])
    )));
}

/// Goad (701.15b-d), as worded on Jeering Homunculus and Disrupt Decorum.
#[test]
fn goad_by_one_or_several_players() {
    ruling!(
        "Jeering Homunculus",
        "If a creature you control has been goaded by multiple opponents, it must attack one of your opponents that hasn't goaded it, as that fulfills the maximum number of goad requirements."
    );
    ruling!(
        "Jeering Homunculus",
        "If a creature you control has been goaded by each of your opponents, the creature must attack an opponent (rather than a planeswalker or battle), but you choose which opponent it attacks."
    );
    ruling!(
        "Jeering Homunculus",
        "If the creature can't attack any of those players but could otherwise attack, it must attack a planeswalker an opponent controls, a battle an opponent controls, or a player who goaded it."
    );
    ruling!(
        "Disrupt Decorum",
        "it must attack one of your opponents that hasn't goaded it"
    );
    cr!("701.15b", "701.15c", "701.15d", "508.1d");
    let mut s = multiplayer(4);
    add(&mut s, [creature(10, P1, 2, 2), planeswalker(40, P2, 3)]);
    let goad =
        |s: &mut State, by: &[PlayerId]| s.permanent_mut(10).unwrap().goaded_by = by.to_vec();
    let all = [pl(P2), pl(P3), pl(P4), pm(40)];
    let legal_targets = |s: &State| -> Vec<Target> {
        all.iter()
            .copied()
            .filter(|t| legal_attack(s, &attack(&[(10, *t)])))
            .collect()
    };
    // Goaded by player 2: players 3 and 4.
    goad(&mut s, &[P2]);
    assert_eq!(legal_targets(&s), vec![pl(P3), pl(P4)]);
    assert!(!legal_attack(&s, &attack(&[])));
    let chk = check_attack(&s, &attack(&[(10, pl(P3))]));
    assert_eq!((chk.obeyed, chk.max_obeyable), (2, 2));
    // Goaded twice by player 2: no additional requirements (701.15d).
    goad(&mut s, &[P2, P2]);
    assert_eq!(
        check_attack(&s, &attack(&[(10, pl(P3))]))
            .requirements
            .len(),
        2
    );
    // Goaded by players 2 and 3: player 4.
    goad(&mut s, &[P2, P3]);
    assert_eq!(legal_targets(&s), vec![pl(P4)]);
    let chk = check_attack(&s, &attack(&[(10, pl(P4))]));
    assert_eq!((chk.obeyed, chk.max_obeyable), (4, 4));
    // Goaded by every opponent: any opponent, not the planeswalker.
    goad(&mut s, &[P2, P3, P4]);
    assert_eq!(legal_targets(&s), vec![pl(P2), pl(P3), pl(P4)]);
    // Goaded by player 2, who is the only player it can attack: player 2 or the
    // planeswalker.
    goad(&mut s, &[P2]);
    for p in [P3, P4] {
        s.effects.push(Effect::CantAttackTarget {
            creatures: Filter::Any,
            targets: Targets::Player(p),
        });
    }
    assert_eq!(legal_targets(&s), vec![pl(P2), pm(40)]);
    assert!(!legal_attack(&s, &attack(&[])));
}

/// Kardur, Doomscourge: "creatures your opponents control attack each combat if able and
/// attack a player other than you if able" (the same requirements as goad, from an effect).
#[test]
fn kardur_doomscourge() {
    ruling!(
        "Kardur, Doomscourge",
        "If the creature can't attack any of those players, or if there are no such players, it must attack you or an opposing planeswalker."
    );
    ruling!(
        "Kardur, Doomscourge",
        "If a creature affected by Kardur's ability could legally attack multiple players and/or planeswalkers, its controller chooses who it attacks."
    );
    cr!("508.1d");
    // Player 2 controls Kardur; player 1 attacks.
    let effects = |s: &mut State| {
        let mine = Filter::ControlledBy(P1);
        s.effects.push(Effect::AttackRequirement {
            creatures: mine.clone(),
            targets: Targets::Any,
        });
        s.effects.push(Effect::AttackRequirement {
            creatures: mine,
            targets: Targets::PlayerOtherThan(vec![P2]),
        });
    };
    let mut s = multiplayer(3);
    add(&mut s, [creature(10, P1, 2, 2), planeswalker(40, P2, 3)]);
    effects(&mut s);
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));
    assert!(!legal_attack(&s, &attack(&[(10, pl(P2))])));
    assert!(!legal_attack(&s, &attack(&[(10, pm(40))])));
    // Two players: no other player to attack, so it attacks player 2 or the planeswalker.
    let mut s = game();
    add(&mut s, [creature(10, P1, 2, 2), planeswalker(40, P2, 3)]);
    effects(&mut s);
    assert!(legal_attack(&s, &attack(&[(10, pl(P2))])));
    assert!(legal_attack(&s, &attack(&[(10, pm(40))])));
    assert!(!legal_attack(&s, &attack(&[])));
}

/// Gideon Jura: "+2: During target opponent's next turn, creatures that player controls
/// attack Gideon Jura if able."
#[test]
fn gideon_jura() {
    ruling!(
        "Gideon Jura",
        "If a creature controlled by the affected player can't attack Gideon Jura (because he's no longer on the battlefield, for example), that player may have it attack you, another one of your planeswalkers, or nothing at all."
    );
    ruling!(
        "Gideon Jura",
        "whatever creatures the targeted opponent controls during the declare attackers step of their next turn must attack Gideon Jura if able"
    );
    cr!("508.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2).tapped(),
            planeswalker(40, P2, 8),
            planeswalker(41, P2, 3),
        ],
    );
    s.effects.push(Effect::AttackRequirement {
        creatures: Filter::ControlledBy(P1),
        targets: Targets::Permanent(40),
    });
    assert!(legal_attack(&s, &attack(&[(10, pm(40))])));
    assert!(!legal_attack(&s, &attack(&[(10, pl(P2))])));
    assert!(!legal_attack(&s, &attack(&[(10, pm(41))])));
    // Gideon gone: anything goes.
    s.permanents.retain(|p| p.id != 40);
    for d in [
        attack(&[]),
        attack(&[(10, pl(P2))]),
        attack(&[(10, pm(41))]),
    ] {
        assert!(legal_attack(&s, &d), "{d:?}");
    }
}

/// Trove of Temptation: "Each opponent must attack you or a planeswalker you control with at
/// least one creature each combat if able." One requirement per attacking player.
#[test]
fn trove_of_temptation() {
    ruling!(
        "Trove of Temptation",
        "Each opponent only has to attack you or a planeswalker you control with one creature total"
    );
    ruling!(
        "Trove of Temptation",
        "If no creatures a player controls are able to attack you or a planeswalker you control, Trove of Temptation's requirement has no effect during that combat."
    );
    ruling!(
        "Trove of Temptation",
        "Attacking your teammate or a planeswalker your teammate controls doesn't satisfy Trove of Temptation's requirement."
    );
    cr!("508.1d", "802.3a", "805.10b");
    let trove = |owner: PlayerId, attacker: PlayerId| Effect::PlayerMustAttack {
        player: attacker,
        targets: Targets::AnyOf(vec![
            Targets::Player(owner),
            Targets::Permanents(Filter::All(vec![
                Filter::Type(CardType::Planeswalker),
                Filter::ControlledBy(owner),
            ])),
        ]),
    };
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            planeswalker(40, P3, 3),
        ],
    );
    s.effects.push(trove(P3, P1));
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));
    assert!(legal_attack(&s, &attack(&[(10, pm(40)), (11, pl(P2))])));
    assert!(!legal_attack(&s, &attack(&[(10, pl(P2)), (11, pl(P2))])));
    assert!(!legal_attack(&s, &attack(&[])));
    // No creature able: no effect.
    for id in [10, 11] {
        s.permanent_mut(id).unwrap().tapped = true;
    }
    assert!(legal_attack(&s, &attack(&[])));

    // Two-Headed Giant: each opponent of player 3 must attack player 3 (not player 4).
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    for (i, t) in [1, 1, 2, 2].into_iter().enumerate() {
        s.players[i].team = Some(t);
    }
    s.options.shared_team_turns = true;
    add(&mut s, [creature(10, P1, 2, 2), creature(20, P2, 2, 2)]);
    s.effects.push(trove(P3, P1));
    s.effects.push(trove(P3, P2));
    assert!(legal_attack(&s, &attack(&[(10, pl(P3)), (20, pl(P3))])));
    let one = check_attack(&s, &attack(&[(10, pl(P3)), (20, pl(P4))]));
    assert!(violates_requirements(&one));
    assert_eq!((one.obeyed, one.max_obeyable), (1, 2));
}

/// Seeker of Slaanesh: "Each opponent must attack with at least one creature each combat if
/// able."
#[test]
fn seeker_of_slaanesh() {
    ruling!(
        "Seeker of Slaanesh",
        "If no creatures a player controls are able to attack, Seeker of Slaanesh's requirement has no effect during that combat."
    );
    ruling!(
        "Seeker of Slaanesh",
        "If there's a cost associated with having a creature attack, its controller isn't forced to pay that cost"
    );
    cr!("508.1d");
    let mut s = game();
    add(&mut s, [creature(10, P1, 2, 2), creature(11, P1, 2, 2)]);
    s.effects.push(Effect::PlayerMustAttack {
        player: P1,
        targets: Targets::Any,
    });
    assert!(!legal_attack(&s, &attack(&[])));
    assert!(legal_attack(&s, &attack_p2(&[11])));
    assert!(legal_attack(&s, &attack_p2(&[10, 11])));
    s.effects.push(Effect::AttackCost {
        player: P2,
        planeswalkers: true,
        amount: 1,
    });
    assert!(legal_attack(&s, &attack(&[])));
}

/// The requirement search stays exact when requirements name targets: with "no more than
/// one creature can attack player 2", the creature that must attack player 2 goes there and
/// the one that must attack the planeswalker goes there.
#[test]
fn search_tells_targets_apart() {
    cr!("508.1d", "802.3a");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksIfAble(Targets::Player(P2))),
            creature(11, P1, 2, 2).with(Ability::AttacksIfAble(Targets::Permanent(40))),
            creature(12, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            planeswalker(40, P3, 3),
            planeswalker(41, P3, 3),
        ],
    );
    s.effects
        .push(Effect::MaxAttackersAgainst { player: P2, max: 1 });
    let ok = attack(&[(10, pl(P2)), (11, pm(40)), (12, pm(41))]);
    let chk = check_attack(&s, &ok);
    assert!(chk.legal, "{:?}", chk.violations);
    assert_eq!(chk.max_obeyable, 3);
    let swapped = check_attack(&s, &attack(&[(10, pm(40)), (11, pl(P2)), (12, pm(41))]));
    assert!(has_violation(&swapped, |v| matches!(
        v,
        Violation::AttackRequirementsNotMaximized { obeyed: 1, max: 3, witness }
            if witness.iter().any(|w| w.creature == 10 && w.target == pl(P2))
                && witness.iter().any(|w| w.creature == 11 && w.target == pm(40))
    )));
}
