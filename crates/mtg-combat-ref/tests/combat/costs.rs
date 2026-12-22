//! Costs to attack or block beyond generic mana (508.1d, 508.1g-j, 509.1c-f): colored and
//! Phyrexian mana, life, sacrifices, taps, discards and other costs; costs keyed to the
//! attacker a creature blocks; costs of {0}; and whether a player can pay.

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

fn res(player: PlayerId, mana: &[&[Color]]) -> Resources {
    Resources {
        player,
        mana: mana
            .iter()
            .map(|c| ManaSource {
                colors: c.to_vec(),
                amount: 1,
                permanent: None,
            })
            .collect(),
        hand: 0,
        other: vec![],
    }
}

fn unpayable(c: &DeclarationCheck) -> bool {
    has_violation(c, |v| matches!(v, Violation::CostUnpayable { .. }))
}

/// Hollow Warrior: "This creature can't attack or block unless you tap an untapped creature
/// you control not declared as an attacking or blocking creature this combat."
#[test]
fn hollow_warrior() {
    ruling!(
        "Hollow Warrior",
        "This card can’t tap itself to allow itself to attack or block. You have to tap a different creature which is not being declared as an attacker or blocker."
    );
    cr!("508.1h", "508.1f", "509.1d");
    let tap = Cost {
        tap: vec![Objects {
            count: 1,
            filter: Filter::Type(CardType::Creature),
            not_declared: true,
        }],
        ..Cost::default()
    };
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4)
                .with(Ability::AttackCost(tap.clone()))
                .with(Ability::BlockCost(tap.clone())),
            creature(11, P1, 2, 2).with(Ability::Vigilance),
        ],
    );
    let with = |ids: &[ObjectId]| {
        let mut d = attack_p2(ids);
        d.resources = vec![res(P1, &[])];
        d
    };
    let alone = check_attack(&s, &with(&[10]));
    assert!(alone.legal, "{:?}", alone.violations);
    assert_eq!(alone.total, tap);
    assert_eq!(
        alone.costs,
        vec![CostItem {
            creature: 10,
            player: P1,
            target: Some(pl(P2)),
            part: CostPart::Own(0),
            cost: tap.clone()
        }]
    );
    // The only other creature attacks too (even with vigilance): nothing to tap.
    assert!(unpayable(&check_attack(&s, &with(&[10, 11]))));
    // The cost need not be paid: with "attacks each combat if able", not attacking is legal.
    s.permanent_mut(10)
        .unwrap()
        .abilities
        .push(Ability::AttacksEachCombatIfAble);
    cr!("508.1d");
    assert!(legal_attack(&s, &with(&[])));

    // Blocking: it taps the other creature, unless that one blocks too.
    s.active_player = P2;
    add(&mut s, [creature(20, P2, 2, 2)]);
    let c = combat_after(&s, &attack(&[(20, pl(P1))]));
    let with = |pairs: &[(ObjectId, &[ObjectId])]| {
        let mut d = block(pairs);
        d.resources = vec![res(P1, &[])];
        d
    };
    let alone = check_block(&s, &c, &with(&[(10, &[20])]));
    assert!(alone.legal, "{:?}", alone.violations);
    assert_eq!(alone.total, tap);
    assert!(unpayable(&check_block(
        &s,
        &c,
        &with(&[(10, &[20]), (11, &[20])])
    )));
}

/// Leviathan: "This creature can't attack unless you sacrifice two Islands." Exalted Dragon:
/// "This creature can't attack unless you sacrifice a land." The costs add up.
#[test]
fn sacrifices() {
    ruling!(
        "Exalted Dragon",
        "This is additive with any other attack costs."
    );
    cr!("508.1h", "508.1j");
    let sac = |n: u32, f: Filter| Cost {
        sacrifice: vec![Objects {
            count: n,
            filter: f,
            not_declared: false,
        }],
        ..Cost::default()
    };
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 10, 10).with(Ability::AttackCost(sac(
                2,
                Filter::Subtype("Island".into()),
            ))),
            creature(11, P1, 5, 5).with(Ability::AttackCost(sac(1, Filter::Type(CardType::Land)))),
            land(30, P1, &["Island"]),
            land(31, P1, &["Island"]),
        ],
    );
    let with = |ids: &[ObjectId]| {
        let mut d = attack_p2(ids);
        d.resources = vec![res(P1, &[])];
        d
    };
    assert!(legal_attack(&s, &with(&[10])));
    assert!(legal_attack(&s, &with(&[11])));
    // Three lands to sacrifice, two in play.
    let both = check_attack(&s, &with(&[10, 11]));
    assert!(unpayable(&both));
    assert_eq!(both.total.sacrifice.len(), 2);
    add(&mut s, [land(32, P1, &["Mountain"])]);
    assert!(legal_attack(&s, &with(&[10, 11])));
}

/// Norn's Annex: "Creatures can't attack you or planeswalkers you control unless their
/// controller pays {W/P} for each of those creatures."
#[test]
fn norns_annex() {
    ruling!(
        "Norn's Annex",
        "if you attack with two creatures, you may pay {W} for one cost and 2 life for the other"
    );
    ruling!(
        "Norn's Annex",
        "If you're at 1 life or less, you can't pay 2 life."
    );
    ruling!(
        "Norn's Annex",
        "your opponents can choose not to attack with a creature with an ability that says it must attack"
    );
    cr!("508.1h", "107.4f", "119.4");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            creature(11, P1, 2, 2),
            planeswalker(40, P2, 4),
        ],
    );
    s.effects.push(Effect::AttackCost {
        player: Some(P2),
        planeswalkers: true,
        targets: None,
        creatures: Filter::Any,
        amount: Cost {
            phyrexian: vec![Color::White],
            ..Cost::default()
        },
    });
    assert!(legal_attack(&s, &attack(&[])));
    let mut d = attack(&[(10, pl(P2)), (11, pm(40))]);
    // One white mana and 2 life.
    d.resources = vec![res(P1, &[&[Color::White]])];
    let chk = check_attack(&s, &d);
    assert!(chk.legal, "{:?}", chk.violations);
    assert_eq!(chk.total.phyrexian, vec![Color::White, Color::White]);
    assert_eq!(chk.total_cost, 2);
    // At 3 life with no white mana: one payment of 2 life, not two.
    s.player_mut(P1).unwrap().life = 3;
    d.resources = vec![res(P1, &[&[Color::Green]])];
    assert!(unpayable(&check_attack(&s, &d)));
    d.attackers.pop();
    assert!(legal_attack(&s, &d));
    // At 2 life it can still be paid; at 1 life it can't.
    s.player_mut(P1).unwrap().life = 2;
    assert!(legal_attack(&s, &d));
    s.player_mut(P1).unwrap().life = 1;
    assert!(unpayable(&check_attack(&s, &d)));
    assert!(legal_attack(&s, &attack(&[])));
}

/// Sivitri, Dragon Master: "creatures can't attack you or planeswalkers you control unless
/// their controller pays 2 life for each of those creatures."
#[test]
fn sivitri_dragon_master() {
    ruling!(
        "Sivitri, Dragon Master",
        "A player who controls a creature that “attacks if able” can decline to pay additional costs to have that creature attack."
    );
    ruling!(
        "Sivitri, Dragon Master",
        "In a Two-Headed Giant game, creatures can attack your teammate and planeswalkers your teammate controls without requiring a life payment."
    );
    cr!("508.1d", "508.1h", "119.4", "805.10b");
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    for (i, t) in [1, 1, 2, 2].into_iter().enumerate() {
        s.players[i].team = Some(t);
    }
    s.options.shared_team_turns = true;
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            creature(11, P1, 2, 2),
        ],
    );
    s.effects.push(Effect::AttackCost {
        player: Some(P3),
        planeswalkers: true,
        targets: None,
        creatures: Filter::Any,
        amount: Cost::life(2),
    });
    // The teammate can be attacked for free, so the creature that must attack attacks them.
    assert!(!legal_attack(&s, &attack(&[])));
    assert!(legal_attack(&s, &attack(&[(10, pl(P4))])));
    assert!(legal_attack(&s, &attack(&[(10, pl(P3))])));
    s.player_mut(P1).unwrap().life = 3;
    let mut d = attack(&[(10, pl(P3)), (11, pl(P3))]);
    d.resources = vec![res(P1, &[])];
    let chk = check_attack(&s, &d);
    assert_eq!(chk.total, Cost::life(4));
    assert!(unpayable(&chk));
}

/// Flooded Woodlands: "Green creatures can't attack unless their controller sacrifices a
/// land of their choice for each green creature they control that's attacking." War Tax:
/// "creatures can't attack unless their controller pays {X} for each attacking creature they
/// control."
#[test]
fn taxes_on_attacking_at_all() {
    cr!("508.1h");
    let mut s = multiplayer(3);
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).color(Color::Green),
            creature(11, P1, 2, 2).color(Color::Red),
            land(30, P1, &["Forest"]),
        ],
    );
    s.effects.push(Effect::AttackCost {
        player: None,
        planeswalkers: false,
        targets: None,
        creatures: Filter::Color(Color::Green),
        amount: Cost {
            sacrifice: vec![Objects {
                count: 1,
                filter: Filter::Type(CardType::Land),
                not_declared: false,
            }],
            ..Cost::default()
        },
    });
    s.effects.push(Effect::AttackCost {
        player: None,
        planeswalkers: false,
        targets: None,
        creatures: Filter::Any,
        amount: Cost::generic(1),
    });
    let chk = check_attack(&s, &attack(&[(10, pl(P2)), (11, pl(P3))]));
    assert_eq!(chk.total_cost, 2);
    assert_eq!(chk.total.sacrifice.len(), 1);
    assert_eq!(chk.costs.len(), 3);
}

/// War Tax / War Cadence with X=0: a cost of {0} is still a cost the player may decline, so a
/// creature that must attack (or block) needn't.
#[test]
fn a_cost_of_zero_is_a_cost() {
    ruling!(
        "War Tax",
        "a cost of zero is not automatically paid, so the controller can choose to not pay"
    );
    ruling!("War Cadence", "a cost of zero is not automatically paid");
    cr!("508.1d", "509.1c");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttacksEachCombatIfAble),
            creature(20, P2, 2, 2).with(Ability::BlocksEachCombatIfAble),
        ],
    );
    s.effects.push(tax(P2, false, 0));
    s.effects.push(block_tax(0));
    let none = check_attack(&s, &attack(&[]));
    assert!(none.legal, "{:?}", none.violations);
    let chk = check_attack(&s, &attack_p2(&[10]));
    assert!(chk.legal);
    assert_eq!((chk.total_cost, chk.costs.len()), (0, 1));
    let c = combat_after(&s, &attack_p2(&[10]));
    assert!(legal_block(&s, &c, &block(&[])));
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
}

/// Hipparion: "This creature can't block creatures with power 3 or greater unless you pay
/// {1}." A cost keyed to the attacker it blocks.
#[test]
fn hipparion() {
    cr!("509.1c", "509.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::AllAbleMustBlock),
            creature(11, P1, 2, 2).with(Ability::AllAbleMustBlock),
            creature(20, P2, 1, 3).with(Ability::BlockCostAgainst {
                attackers: Filter::PowerAtLeast(3),
                cost: Cost::generic(1),
            }),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    // The free block obeys one Lure; blocking the 3-power creature would cost {1}.
    assert!(legal_block(&s, &c, &block(&[(20, &[11])])));
    assert!(!legal_block(&s, &c, &block(&[])));
    let paid = check_block(&s, &c, &block(&[(20, &[10])]));
    assert!(paid.legal, "{:?}", paid.violations);
    assert_eq!(paid.total_cost, 1);
    assert_eq!(paid.costs[0].part, CostPart::OwnAgainst(0, 10));
    assert_eq!(block_cost(&s, 20), 0);

    // A cost for each such attacker it blocks: able to block two, paying to block one Lure
    // creature doesn't oblige paying to block the other as well.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::AllAbleMustBlock),
            creature(11, P1, 4, 4).with(Ability::AllAbleMustBlock),
            creature(20, P2, 1, 3)
                .with(Ability::CanBlockAdditional(1))
                .with(Ability::BlockCostAgainst {
                    attackers: Filter::PowerAtLeast(3),
                    cost: Cost::generic(1),
                }),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    assert!(legal_block(&s, &c, &block(&[])));
    let one = check_block(&s, &c, &block(&[(20, &[10])]));
    assert!(one.legal, "{:?}", one.violations);
    assert_eq!((one.obeyed, one.max_obeyable, one.total_cost), (1, 1, 1));
    let both = check_block(&s, &c, &block(&[(20, &[10, 11])]));
    assert!(both.legal, "{:?}", both.violations);
    assert_eq!(both.total_cost, 2);
}

/// Awesome Presence: "Enchanted creature can't be blocked unless defending player pays {3}
/// for each creature they control that's blocking it."
#[test]
fn awesome_presence() {
    ruling!(
        "Awesome Presence",
        "In the Two-Headed Giant format, you still only have to pay once per creature."
    );
    cr!("509.1c", "509.1d");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 4, 4)
                .with(Ability::BlockersPay(Cost::generic(3)))
                .with(Ability::MustBeBlockedIfAble),
            creature(20, P2, 2, 2),
            creature(21, P2, 2, 2),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    // "Must be blocked if able" doesn't oblige paying.
    assert!(legal_block(&s, &c, &block(&[])));
    let two = check_block(&s, &c, &block(&[(20, &[10]), (21, &[10])]));
    assert!(two.legal);
    assert_eq!(two.total_cost, 6);
    assert_eq!(
        two.costs.iter().map(|c| c.part).collect::<Vec<_>>(),
        vec![
            CostPart::AttackerAbility(10, 0),
            CostPart::AttackerAbility(10, 0)
        ]
    );
    let mut d = block(&[(20, &[10])]);
    d.max_payable = Some(2);
    assert!(has_violation(&check_block(&s, &c, &d), |v| matches!(
        v,
        Violation::CostUnaffordable {
            total: 3,
            max_payable: 2
        }
    )));

    // Two-Headed Giant: both defending players' creatures may block it (805.10d), and each
    // blocking creature is paid for once, by its controller.
    cr!("805.10d");
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    for (i, t) in [1, 1, 2, 2].into_iter().enumerate() {
        s.players[i].team = Some(t);
    }
    s.options.shared_team_turns = true;
    add(
        &mut s,
        [
            creature(10, P1, 4, 4).with(Ability::BlockersPay(Cost::generic(3))),
            creature(30, P3, 2, 2),
            creature(31, P4, 2, 2),
        ],
    );
    let c = combat_after(&s, &attack(&[(10, pl(P3))]));
    let team = check_block(&s, &c, &block(&[(30, &[10]), (31, &[10])]));
    assert!(team.legal, "{:?}", team.violations);
    assert_eq!(team.total_cost, 6);
    assert_eq!(
        team.costs
            .iter()
            .map(|c| (c.creature, c.player))
            .collect::<Vec<_>>(),
        vec![(30, P3), (31, P4)]
    );
}

/// Heat Wave: "Nonblue creatures can't block creatures you control unless their controller
/// pays 1 life for each blocking creature they control."
#[test]
fn heat_wave() {
    cr!("509.1d", "509.1f");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P1, 2, 2),
            creature(20, P2, 2, 2)
                .color(Color::Green)
                .with(Ability::CanBlockAdditional(1)),
            creature(21, P2, 2, 2).color(Color::Blue),
        ],
    );
    // "Blue creatures can't block creatures you control" (every attacker is player 1's).
    s.effects
        .push(Effect::CantBlock(Filter::Color(Color::Blue)));
    s.effects.push(Effect::BlockCost {
        amount: Cost::life(1),
        blockers: Filter::Not(Box::new(Filter::Color(Color::Blue))),
        attackers: Filter::ControlledBy(P1),
    });
    let c = combat_after(&s, &attack_p2(&[10, 11]));
    // One payment per blocking creature, however many it blocks.
    let chk = check_block(&s, &c, &block(&[(20, &[10, 11])]));
    assert!(chk.legal, "{:?}", chk.violations);
    assert_eq!(chk.total, Cost::life(1));
    // A blue creature can't block them at all, and wouldn't be taxed if it could.
    let blue = check_block(&s, &c, &block(&[(20, &[10]), (21, &[11])]));
    assert!(has_violation(&blue, |v| matches!(
        v,
        Violation::CantBlockByEffect { creature: 21, .. }
    )));
    assert_eq!(blue.total, Cost::life(1));
    s.player_mut(P2).unwrap().life = 0;
    let mut d = block(&[(20, &[10])]);
    d.resources = vec![res(P2, &[])];
    assert!(unpayable(&check_block(&s, &c, &d)));
}

/// Mana of the right colors: a colored cost can't be paid with mana of another color, and a
/// permanent tapped for mana can't also pay a tap cost.
#[test]
fn colored_mana_and_taps() {
    cr!("508.1i", "508.1j");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttackCost(Cost {
                colored: vec![Color::Blue],
                generic: 1,
                ..Cost::default()
            })),
            creature(11, P1, 2, 2).with(Ability::AttackCost(Cost {
                tap: vec![Objects {
                    count: 1,
                    filter: Filter::Type(CardType::Land),
                    not_declared: false,
                }],
                ..Cost::default()
            })),
            land(30, P1, &["Island"]),
            land(31, P1, &["Forest"]),
        ],
    );
    let src = |colors: &[Color], id| ManaSource {
        colors: colors.to_vec(),
        amount: 1,
        permanent: Some(id),
    };
    let mut d = attack_p2(&[10]);
    d.resources = vec![Resources {
        player: P1,
        mana: vec![src(&[Color::Blue], 30), src(&[Color::Green], 31)],
        hand: 0,
        other: vec![],
    }];
    assert!(check_attack(&s, &d).legal);
    d.resources[0].mana = vec![src(&[Color::Green], 31), src(&[Color::Green], 31)];
    assert!(unpayable(&check_attack(&s, &d)));
    // Both: {1}{U} and a land to tap: three lands needed, two there.
    d.resources[0].mana = vec![src(&[Color::Blue], 30), src(&[Color::Green], 31)];
    d.attackers = attack_p2(&[10, 11]).attackers;
    assert!(unpayable(&check_attack(&s, &d)));
    add(&mut s, [land(32, P1, &["Plains"])]);
    assert!(check_attack(&s, &d).legal);

    // A creature that attacks is tapped (508.1f) before costs are paid: without vigilance it
    // makes no mana for them.
    cr!("508.1f");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::AttackCost(Cost::generic(1))),
            creature(12, P1, 1, 1),
        ],
    );
    let mut d = attack_p2(&[10, 12]);
    d.resources = vec![Resources {
        player: P1,
        mana: vec![src(&[Color::Green], 12)],
        hand: 0,
        other: vec![],
    }];
    assert!(unpayable(&check_attack(&s, &d)));
    s.permanent_mut(12)
        .unwrap()
        .abilities
        .push(Ability::Vigilance);
    assert!(check_attack(&s, &d).legal);
}

/// Onakke Oathkeeper: "Creatures can't attack planeswalkers you control unless their controller
/// pays {1} for each creature they control that's attacking a planeswalker you control." A tax
/// on a set of targets: attacking its controller, or a teammate's planeswalker, is free.
#[test]
fn onakke_oathkeeper() {
    ruling!(
        "Onakke Oathkeeper",
        "In a Two-Headed Giant game, creatures can attack planeswalkers your teammate controls without requiring a mana payment."
    );
    cr!("508.1h", "805.10b");
    let mut s = game();
    s.players = vec![player(P1), player(P2), player(P3), player(P4)];
    for (i, t) in [1, 1, 2, 2].into_iter().enumerate() {
        s.players[i].team = Some(t);
    }
    s.options.shared_team_turns = true;
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            creature(11, P2, 2, 2),
            planeswalker(43, P3, 3),
            planeswalker(44, P4, 3),
        ],
    );
    s.effects.push(Effect::AttackCost {
        player: None,
        planeswalkers: false,
        targets: Some(Targets::Permanents(Filter::All(vec![
            Filter::Type(CardType::Planeswalker),
            Filter::ControlledBy(P3),
        ]))),
        creatures: Filter::Any,
        amount: Cost::generic(1),
    });
    let chk = check_attack(&s, &attack(&[(10, pm(43)), (11, pm(44))]));
    assert!(chk.legal, "{:?}", chk.violations);
    assert_eq!(
        chk.costs
            .iter()
            .map(|c| (c.creature, c.player, c.target))
            .collect::<Vec<_>>(),
        vec![(10, P1, Some(pm(43)))]
    );
    assert_eq!(check_attack(&s, &attack(&[(10, pl(P3))])).total_cost, 0);
}
