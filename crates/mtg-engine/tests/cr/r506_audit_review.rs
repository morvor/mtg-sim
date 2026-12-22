//! Review of the combat audit (CR 506–511). Requirements on large boards (CR 508.1d,
//! 509.1c): the maximum number of requirements obeyed is found whether the creatures are
//! alike (tokens: the search tries each way of splitting alike creatures once) or all
//! different (too many declarations to try: the search starts from greedy declarations
//! that need no cost and break no restriction); and a few damage and blocking
//! interactions the audit didn't reach.

use crate::r506_audit_common::*;
use crate::r506_common::{bf, block, custom_with, declare, go_to, vanilla, with_counters_base};
use mtg_engine::game::GameConfig;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `n` creatures for `p`: Grizzly Bears, or (`different`) 2/2 creatures with different
/// names, which the search can't treat as interchangeable.
fn creatures(t: &mut TestGame, p: PlayerId, n: usize, different: bool) -> Vec<ObjectId> {
    (0..n)
        .map(|i| {
            if different {
                bf(t, p, vanilla(&format!("Test Soldier {i}"), 2, 2))
            } else {
                t.battlefield(p, "Grizzly Bears")
            }
        })
        .collect()
}

#[test]
fn creatures_that_must_block_on_a_large_board_block_where_no_cost_is_needed() {
    cr!("509.1c", "509.1d");
    interp!("requirement-search-budget");
    supported("Awesome Presence");
    supported("Grand Melee");
    for different in [false, true] {
        let mut t = TestGame::new(2);
        // Grand Melee: all creatures attack and block each combat if able. Awesome
        // Presence on the Giant: "Enchanted creature can't be blocked unless defending
        // player pays {3} for each creature they control that's blocking it."
        t.battlefield(P0, "Grand Melee");
        let giant = t.battlefield(P0, "Hill Giant");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let presence = t.battlefield(P0, "Awesome Presence");
        assert!(t.g.attach(presence, Entity::Object(giant)));
        let mine = creatures(&mut t, P1, 17, different);
        t.set_step(P0, Step::BeginningOfCombat);
        declare(
            &mut t,
            &[(giant, Entity::Player(P1)), (bears, Entity::Player(P1))],
        );
        // P1 has no mana: each of its creatures blocks the Bears, which costs nothing
        // (blocking the Giant would need {3} each, which P1 isn't required to pay).
        go_to(&mut t, Step::DeclareBlockers);
        assert!(blockers_of(&t, giant).is_empty(), "different: {different}");
        assert_eq!(blockers_of(&t, bears).len(), mine.len());
    }
}

#[test]
fn twenty_goaded_creatures_under_crawlspace_all_attack() {
    cr!("508.1c", "508.1d", "701.15b", "802.3a");
    interp!("requirement-search-budget");
    for different in [false, true] {
        // Three players: P1 goaded P0's twenty creatures; P2 controls Crawlspace ("No more
        // than two creatures can attack you each combat"). All twenty attack (each obeys
        // "attacks each combat if able"), two of them P2 ("a player other than P1"),
        // eighteen P1.
        let mut t = TestGame::with_config(
            3,
            GameConfig {
                attack_multiple_players: true,
                ..Default::default()
            },
        );
        t.battlefield(P2, "Crawlspace");
        let mine = creatures(&mut t, P0, 20, different);
        for c in &mine {
            t.g.objects[c.0 as usize].goaded_by = vec![P1];
        }
        t.set_step(P0, Step::BeginningOfCombat);
        declare(&mut t, &[]);
        go_to(&mut t, Step::DeclareAttackers);
        let at = |p: PlayerId| {
            mine.iter()
                .filter(|c| attacks(&t, **c) == Some(Entity::Player(p)))
                .count()
        };
        assert_eq!((at(P1), at(P2)), (18, 2), "different: {different}");
    }
}

#[test]
fn twenty_goaded_mogg_flunkies_under_crawlspace_all_attack() {
    cr!("508.1c", "508.1d", "701.15b", "802.3a");
    interp!("requirement-search-budget");
    supported("Mogg Flunkies");
    // As above, with twenty Mogg Flunkies ("can't attack or block alone"): no creature can
    // be added to a declaration on its own, so only a search over how the alike creatures
    // split among P1, P2 and not attacking finds that all of them attack.
    let mut t = TestGame::with_config(
        3,
        GameConfig {
            attack_multiple_players: true,
            ..Default::default()
        },
    );
    t.battlefield(P2, "Crawlspace");
    let mine: Vec<ObjectId> = (0..20)
        .map(|_| t.battlefield(P0, "Mogg Flunkies"))
        .collect();
    for c in &mine {
        t.g.objects[c.0 as usize].goaded_by = vec![P1];
    }
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[]);
    go_to(&mut t, Step::DeclareAttackers);
    let at = |p: PlayerId| {
        mine.iter()
            .filter(|c| attacks(&t, **c) == Some(Entity::Player(p)))
            .count()
    };
    assert_eq!((at(P1), at(P2)), (18, 2));
}

#[test]
fn twenty_two_goaded_mogg_flunkies_and_a_loyal_pegasus_all_attack() {
    cr!("508.1c", "508.1d", "701.15b");
    interp!("requirement-search-budget");
    ruling!(
        "Form of the Dragon",
        "Unless some effect explicitly says otherwise, a creature that can’t attack you can still attack a planeswalker you control."
    );
    supported("Mogg Flunkies");
    supported("Loyal Pegasus");
    supported("Form of the Dragon");
    supported("Crawlspace");
    // Three players. P1 goaded P0's creatures and controls Form of the Dragon ("Creatures
    // without flying can't attack you") and three planeswalkers; P2 controls Crawlspace
    // ("No more than two creatures can attack you each combat"). P0 controls a Mogg
    // Flunkies, then Loyal Pegasus (flying), then twenty-one more Mogg Flunkies, none of
    // which can attack alone. The most requirements: all twenty-three attack, two of them
    // P2 (a player other than P1), the others P1's planeswalkers (or P1, the Pegasus). No
    // creature can be added to a declaration on its own, so only the search over how the
    // alike Flunkies split finds it (mutation-2 combat.rs sample, `1536:34`: keyed with the
    // Pegasus's attack options, which include P1, the first Flunky wasn't grouped with the
    // others, and the search, with too many declarations to try them all counted that way,
    // stopped short).
    let mut t = TestGame::with_config(
        3,
        GameConfig {
            attack_multiple_players: true,
            ..Default::default()
        },
    );
    t.battlefield(P1, "Form of the Dragon");
    for i in 0..3 {
        let walker = custom_with(&format!("Walker {i}"), "Planeswalker", None, vec![]);
        bf(&mut t, P1, with_counters_base(walker, Some(5), None));
    }
    t.battlefield(P2, "Crawlspace");
    let mut mine = vec![t.battlefield(P0, "Mogg Flunkies")];
    mine.push(t.battlefield(P0, "Loyal Pegasus"));
    mine.extend((0..21).map(|_| t.battlefield(P0, "Mogg Flunkies")));
    for c in &mine {
        t.g.objects[c.0 as usize].goaded_by = vec![P1];
    }
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[]);
    go_to(&mut t, Step::DeclareAttackers);
    assert_eq!(attackers(&t).len(), 23);
    let to_p2 = mine
        .iter()
        .filter(|c| attacks(&t, **c) == Some(Entity::Player(P2)))
        .count();
    assert_eq!(to_p2, 2);
    // The Flunkies that don't attack P2 attack P1's planeswalkers.
    assert!(mine.iter().filter(|c| **c != mine[1]).all(|c| matches!(
        attacks(&t, *c),
        Some(Entity::Player(P2)) | Some(Entity::Object(_))
    )));
}

#[test]
fn seventeen_creatures_that_must_block_all_block_with_an_attacker_only_one_can_block() {
    cr!("509.1b", "509.1c");
    interp!("requirement-search-budget");
    supported("Tahngarth, First Mate");
    for different in [false, true] {
        let mut t = TestGame::new(2);
        // Grand Melee; Tahngarth "can't be blocked by more than one creature".
        t.battlefield(P0, "Grand Melee");
        let tahngarth = t.battlefield(P0, "Tahngarth, First Mate");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let mine = creatures(&mut t, P1, 17, different);
        t.set_step(P0, Step::BeginningOfCombat);
        declare(
            &mut t,
            &[(tahngarth, Entity::Player(P1)), (bears, Entity::Player(P1))],
        );
        // Not blocking with any of them is illegal: all seventeen can block.
        block(&mut t, P1, &[]);
        go_to(&mut t, Step::DeclareBlockers);
        assert!(
            blockers_of(&t, tahngarth).len() <= 1,
            "different: {different}"
        );
        assert_eq!(
            blockers_of(&t, tahngarth).len() + blockers_of(&t, bears).len(),
            mine.len(),
            "different: {different}"
        );
    }
}

#[test]
fn twelve_mogg_flunkies_that_must_block_all_block_with_a_lured_attacker_only_one_can_block() {
    cr!("509.1b", "509.1c");
    interp!("requirement-search-budget");
    ruling!(
        "Mogg Flunkies",
        "If you control more than one Mogg Flunkies, they can attack or block together, even if no other creatures attack or block."
    );
    supported("Mogg Flunkies");
    supported("Charging Rhino");
    // Grand Melee: each of twelve Mogg Flunkies ("can't attack or block alone") must block
    // if able. Lure on Charging Rhino ("can't be blocked by more than one creature"): each
    // Flunky must block it, and only one can. The most requirements: all twelve block, one
    // of them the Rhino. No Flunky can be added to a declaration on its own, and every
    // Flunky blocking the Rhino (each one's best block) breaks the Rhino's restriction, so
    // neither greedy start is legal: only the search over how the alike Flunkies split
    // between the two attackers finds it (mutation-2 combat.rs sample, `2386:32`: with the
    // grouping turned off, the budgeted search over 3^12 declarations stopped short).
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grand Melee");
    let rhino = t.battlefield(P0, "Charging Rhino");
    let lure = t.battlefield(P0, "Lure");
    assert!(t.g.attach(lure, Entity::Object(rhino)));
    let bears = t.battlefield(P0, "Grizzly Bears");
    let flunkies: Vec<ObjectId> = (0..12)
        .map(|_| t.battlefield(P1, "Mogg Flunkies"))
        .collect();
    t.set_step(P0, Step::BeginningOfCombat);
    declare(
        &mut t,
        &[(rhino, Entity::Player(P1)), (bears, Entity::Player(P1))],
    );
    block(&mut t, P1, &[]);
    go_to(&mut t, Step::DeclareBlockers);
    assert_eq!(blockers_of(&t, rhino).len(), 1);
    assert_eq!(blockers_of(&t, bears).len(), 11);
    assert!(flunkies.iter().all(|f| blocking(&t, *f).len() == 1));
}

#[test]
fn an_attacker_that_must_be_blocked_is_blocked_by_the_only_creature_able_to_block_it() {
    cr!("509.1c");
    interp!("requirement-search-budget");
    ruling!(
        "Irresistible Prey",
        "If the affected creature attacks, the defending player must assign at least one blocker to it during the declare blockers step, unless that player controls no creatures that could block it."
    );
    supported("Irresistible Prey");
    for different in [false, true] {
        // Irresistible Prey on Serra Angel: "Target creature must be blocked this turn if
        // able." Of P1's eighteen creatures only Giant Spider (reach), the first, can block
        // it; the seventeen others can block only the Grizzly Bears. Declaring no blockers
        // is illegal. No greedy start places a blocker for a requirement on an attacker,
        // and the search tries the Spider's choices first: counting the requirement while
        // no blocker left could block the Angel, the bound let the budget go on the
        // declarations without the Spider's block, so that with seventeen different
        // creatures (too many declarations to try them all) declaring no blockers was
        // accepted (found reviewing mutation-2's combat.rs sample).
        let mut t = TestGame::new(2);
        let spider = t.battlefield(P1, "Giant Spider");
        creatures(&mut t, P1, 17, different);
        let angel = t.battlefield(P0, "Serra Angel");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let prey = t.hand(P0, "Irresistible Prey");
        t.lands(P0, "Forest", 1);
        t.cast(P0, prey).target(angel).go();
        t.resolve_all();
        t.set_step(P0, Step::BeginningOfCombat);
        declare(
            &mut t,
            &[(angel, Entity::Player(P1)), (bears, Entity::Player(P1))],
        );
        block(&mut t, P1, &[]);
        go_to(&mut t, Step::DeclareBlockers);
        assert_eq!(
            blockers_of(&t, angel),
            vec![spider],
            "different: {different}"
        );
    }
}

/// Three players: P1 controls Trove of Temptation and Form of the Dragon ("Creatures
/// without flying can't attack you"). P0's Serra Angel, then seventeen creatures without
/// flying (alike or all different), all able to attack P2. Declares `angel_to` for the
/// Angel and P2 for the others, and returns the game at the declare attackers step with
/// the Angel.
fn trove_board(different: bool, angel_to: Option<Entity>) -> (TestGame, ObjectId) {
    let mut t = TestGame::with_config(
        3,
        GameConfig {
            attack_multiple_players: true,
            ..Default::default()
        },
    );
    t.battlefield(P1, "Trove of Temptation");
    t.battlefield(P1, "Form of the Dragon");
    let angel = t.battlefield(P0, "Serra Angel");
    let mine = creatures(&mut t, P0, 17, different);
    t.set_step(P0, Step::BeginningOfCombat);
    let mut decl: Vec<(ObjectId, Entity)> = mine.iter().map(|c| (*c, Entity::Player(P2))).collect();
    if let Some(to) = angel_to {
        decl.insert(0, (angel, to));
    }
    declare(&mut t, &decl);
    go_to(&mut t, Step::DeclareAttackers);
    (t, angel)
}

#[test]
fn trove_of_temptation_binds_the_only_creature_able_to_attack_its_controller() {
    cr!("508.1d");
    interp!("requirement-search-budget");
    ruling!(
        "Trove of Temptation",
        "Each opponent only has to attack you or a planeswalker you control with one creature total, not one creature for you and one for each planeswalker you control. Other creatures are free to attack other players or other planeswalkers, or to not attack at all."
    );
    for different in [false, true] {
        // Only the Angel can attack P1, so it must ("Each opponent must attack you or a
        // planeswalker you control with at least one creature each combat if able"):
        // attacking with the seventeen others alone is illegal, and the engine declares a
        // legal attack instead. A requirement on a declaration as a whole gets no creature
        // from the greedy starts, and the search tries the Angel's choices first: counting
        // the requirement while no creature left could attack P1, the bound let the budget
        // go on the declarations without the Angel attacking P1, so that with seventeen
        // different creatures the illegal attack was accepted (found reviewing mutation-2's
        // combat.rs sample).
        let (t, angel) = trove_board(different, None);
        assert_eq!(
            attacks(&t, angel),
            Some(Entity::Player(P1)),
            "different: {different}"
        );
        // The Angel attacking P1 is enough: the others are free to attack P2.
        let (t, angel) = trove_board(different, Some(Entity::Player(P1)));
        assert_eq!(
            attacks(&t, angel),
            Some(Entity::Player(P1)),
            "different: {different}"
        );
        assert_eq!(attackers(&t).len(), 18, "different: {different}");
    }
}

#[test]
fn thirty_goaded_creatures_in_a_two_player_game_all_attack_their_goader() {
    cr!("508.1d", "701.15b");
    for different in [false, true] {
        // "Attacks a player other than [P1] if able" can't be obeyed: P1 is the only
        // opponent. Each creature still attacks (CR 701.15b).
        let mut t = TestGame::new(2);
        let mine = creatures(&mut t, P0, 30, different);
        for c in &mine {
            t.g.objects[c.0 as usize].goaded_by = vec![P1];
        }
        t.set_step(P0, Step::BeginningOfCombat);
        declare(
            &mut t,
            &mine[..29]
                .iter()
                .map(|c| (*c, Entity::Player(P1)))
                .collect::<Vec<_>>(),
        );
        go_to(&mut t, Step::DeclareAttackers);
        assert_eq!(attackers(&t).len(), 30, "different: {different}");
    }
}

#[test]
fn creatures_that_must_block_any_of_three_lure_creatures_each_block_one() {
    cr!("509.1c");
    supported("Prized Unicorn");
    // Prized Unicorn: "All creatures able to block this creature do so." Each Grizzly Bears
    // can block only one of them: it obeys one of its three requirements.
    let mut t = TestGame::new(2);
    let unicorns: Vec<ObjectId> = (0..3)
        .map(|_| t.battlefield(P0, "Prized Unicorn"))
        .collect();
    let mine = creatures(&mut t, P1, 10, false);
    t.set_step(P0, Step::BeginningOfCombat);
    let d: Vec<(ObjectId, Entity)> = unicorns.iter().map(|u| (*u, Entity::Player(P1))).collect();
    declare(&mut t, &d);
    block(&mut t, P1, &[(mine[0], unicorns[0])]);
    go_to(&mut t, Step::DeclareBlockers);
    for b in &mine {
        assert_eq!(blocking(&t, *b).len(), 1);
    }
}

#[test]
fn a_creature_that_can_block_two_lure_creatures_blocks_both() {
    cr!("509.1c");
    supported("Night Market Guard");
    // Night Market Guard "can block an additional creature each combat": blocking both
    // Prized Unicorns obeys both requirements, so blocking one is illegal.
    let mut t = TestGame::new(2);
    let u1 = t.battlefield(P0, "Prized Unicorn");
    let u2 = t.battlefield(P0, "Prized Unicorn");
    let guard = t.battlefield(P1, "Night Market Guard");
    t.set_step(P0, Step::BeginningOfCombat);
    declare(
        &mut t,
        &[(u1, Entity::Player(P1)), (u2, Entity::Player(P1))],
    );
    block(&mut t, P1, &[(guard, u1)]);
    go_to(&mut t, Step::DeclareBlockers);
    let mut b = blocking(&t, guard);
    b.sort();
    let mut want = vec![u1, u2];
    want.sort();
    assert_eq!(b, want);
}

#[test]
fn trample_over_planeswalkers_reaches_the_defending_player_past_a_blocker_once_the_planeswalker_left(
) {
    cr!("702.19e", "702.19b");
    supported("Thrasta, Tempest's Roar");
    // Thrasta (7/7 trample, trample over planeswalkers) attacks Jace and is blocked by
    // Grizzly Bears; Jace leaves before combat damage. Lethal damage to the Bears, the rest
    // to Jace's controller (whom Thrasta isn't attacking).
    let mut t = TestGame::new(2);
    let thrasta = t.battlefield(P0, "Thrasta, Tempest's Roar");
    let jace = t.battlefield(P1, "Jace Beleren");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(thrasta, Entity::Object(jace))]);
    block(&mut t, P1, &[(bears, thrasta)]);
    go_to(&mut t, Step::DeclareBlockers);
    let owner = t.obj_now(jace).owner;
    t.g.move_object(
        jace,
        Zone::Graveyard(owner),
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    t.g.flush_events();
    assert!(t.g.is_attacking(thrasta));
    assert_eq!(attacks(&t, thrasta), None);
    t.script.lock().unwrap().asked.clear();
    // All 7 to the player: illegal (the Bears need lethal damage first), and replaced by
    // the default.
    assign(&mut t, P0, &[0, 7]);
    go_to(&mut t, Step::CombatDamage);
    let d = damage_decisions(&t);
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].2, vec![Entity::Object(bears), Entity::Player(P1)]);
    assert_eq!(d[0].3, vec![2]);
    assert_eq!(t.life(P1), 15);
    t.settle();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
}

#[test]
fn an_attack_whose_cost_cant_be_paid_the_way_chosen_is_undone_and_its_attackers_untap() {
    cr!("508.1", "508.1f", "508.1j", "734.1", "107.4f");
    supported("Norn's Annex");
    // Norn's Annex: attacking P1 needs {W/P}. P0 has no white mana but 20 life, so the
    // attack can be paid for; P0 chooses to pay {W} rather than 2 life, and can't. The
    // declaration is illegal and the game returns to the moment before it: the Bears,
    // tapped as they were declared, are untapped again, and no creature attacks.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Norn's Annex");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Island", 1);
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(bears, Entity::Player(P1))]);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    go_to(&mut t, Step::DeclareAttackers);
    assert!(
        t.asked()
            .iter()
            .any(|(p, d)| *p == P0
                && matches!(d, mtg_engine::decision::Decision::ChooseOption { .. }))
    );
    assert!(attackers(&t).is_empty());
    assert!(!t.obj_now(bears).tapped);
    assert_eq!(t.life(P0), 20);
}
