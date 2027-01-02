//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-07), in our own
//! words: abilities that trigger as objects change zones, and whether the game looks back
//! in time for them (CR 603.6, 603.10).

use crate::r_residue_counters_common::{obj, stack_library, supported};
use crate::r_s06_common::{attach_new, give_control};
use crate::r_s11_common::triggered_from;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::game::GameResult;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn hostility_put_into_the_graveyard_from_exile_under_yixlid_jailer() {
    cr!("603.6c", "603.10");
    ruling!(
        "Yixlid Jailer",
        "This includes abilities that trigger when a card is put into a graveyard \"from anywhere,\" even if that card was on the battlefield."
    );
    rulesguru!(95);
    for jailer in [true, false] {
        let mut t = game(&["Hostility", "Yixlid Jailer", "Mind Raker"]);
        if jailer {
            t.battlefield(P0, "Yixlid Jailer");
        }
        let h = t.exile(P0, "Hostility");
        t.answer_yes(P1, true);
        t.answer_choose(P1, &[obj(h)]);
        t.enter(P1, "Mind Raker");
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, "Hostility"), jailer);
        assert!(!t.in_exile("Hostility"));
    }
}

#[test]
fn lifeline_as_everything_dies_waits_for_a_creature_as_it_resolves() {
    cr!("603.4", "603.10a", "608.2c");
    ruling!(
        "Lifeline",
        "there must be at least one creature on the battlefield at the time the ability resolves"
    );
    interp!("lookback-intervening-if-sees-the-board-before");
    rulesguru!(137);
    // Lifeline triggers for each of them, looking back. With seven cards in the graveyard
    // Kirtar's Wrath has made two Spirits by the time the abilities resolve; otherwise
    // there's no creature then.
    for threshold in [false, true] {
        let mut t = game(&["Lifeline", "Kirtar's Wrath"]);
        let lifeline = t.battlefield(P0, "Lifeline");
        for _ in 0..2 {
            t.battlefield(P0, "Lizard Warrior");
        }
        if threshold {
            for _ in 0..7 {
                t.graveyard(P1, "Island");
            }
        }
        sorcery(&mut t, P1, "Kirtar's Wrath", "WWCCCC", &[]);
        assert_eq!(token_names(&t, P1).len(), if threshold { 2 } else { 0 });
        assert_eq!(triggered_from(&t, lifeline), 2, "threshold: {threshold}");
        t.advance_to(P1, Step::End);
        t.resolve_all();
        let back = t.named_on_battlefield("Lizard Warrior").len();
        assert_eq!(back, if threshold { 2 } else { 0 });
    }
}

#[test]
fn a_borrowed_lichs_mastery_leaves_with_its_owner() {
    cr!("603.6c", "800.4a", "603.10a", "104.3e");
    rulesguru!(184);
    supported("Lich's Mastery");
    let mut t = main_phase(3);
    let mastery = t.battlefield(P1, "Lich's Mastery");
    give_control(&mut t, mastery, P0);
    let wurm = t.battlefield(P2, "Craw Wurm");
    t.g.players[1].life = 5;
    t.set_step(P2, Step::PrecombatMain);
    t.answer(
        P2,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(wurm, Entity::Player(P1))]),
    );
    t.g.run_until(10_000, |g| g.result.is_some());
    assert!(t.has_lost(P1));
    assert!(t.named_on_battlefield("Lich's Mastery").is_empty());
    // Its ability triggers for its last controller, who loses.
    assert!(t.has_lost(P0));
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P2])));
}

#[test]
fn golgari_brownscale_leaving_the_graveyard_under_yixlid_jailer() {
    cr!("603.10a", "613.1f", "608.2c");
    rulesguru!(193, 194);
    // March of the Drowned; and Grave Exchange, which has the Jailer sacrificed only after
    // the card has left the graveyard.
    for (spell, mana) in [("March of the Drowned", "B"), ("Grave Exchange", "BBCCCC")] {
        for jailer in [true, false] {
            let mut t = game(&["Golgari Brownscale", "Yixlid Jailer", spell]);
            t.battlefield(
                P1,
                if jailer {
                    "Yixlid Jailer"
                } else {
                    "Grizzly Bears"
                },
            );
            let scale = t.graveyard(P0, "Golgari Brownscale");
            let card = t.hand(P0, spell);
            let mut targets = vec![obj(scale)];
            if spell == "Grave Exchange" {
                targets.push(Entity::Player(P1));
            } else {
                t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
            }
            cast_for(&mut t, P0, card, mana, &targets);
            t.resolve_all();
            assert!(t.in_hand(P0, "Golgari Brownscale"));
            if spell == "Grave Exchange" {
                assert_eq!(t.graveyard_size(P1), 1);
            }
            assert_eq!(t.life(P0), if jailer { 20 } else { 22 }, "{spell} {jailer}");
        }
    }
}

#[test]
fn a_token_copy_of_bridge_from_below_never_works_from_the_graveyard() {
    cr!("603.10a", "603.4", "111.7");
    rulesguru!(537);
    let mut t = game(&["Bridge from Below", "Soulscour"]);
    let bridge = t.battlefield(P0, "Bridge from Below");
    make_token(&mut t, bridge);
    t.battlefield(P0, "Muck Rats");
    sorcery(&mut t, P0, "Soulscour", "WWWCCCCCCC", &[]);
    assert_eq!(triggered_from(&t, bridge), 0);
    t.resolve_all();
    assert!(token_names(&t, P0).is_empty());
    assert!(t.in_graveyard(P0, "Muck Rats"));
}

#[test]
fn lifeline_as_a_creature_is_devoured() {
    cr!("603.4", "603.10a", "614.12", "702.82a");
    interp!("lookback-intervening-if-sees-the-board-before");
    rulesguru!(302);
    // Immediately before the Wurm entered and the creature died, no other creature was on the
    // battlefield. With a third creature there, Lifeline triggers.
    for third in [false, true] {
        let mut t = game(&["Lifeline", "Gorger Wurm"]);
        let lifeline = t.battlefield(P0, "Lifeline");
        let food = t.battlefield(P0, "Vastwood Gorger");
        if third {
            t.battlefield(P1, "Grizzly Bears");
        }
        t.answer_choose(P0, &[obj(food)]);
        let wurm = cast_out(&mut t, P0, "Gorger Wurm", "RGCCC", &[]);
        assert_eq!(t.counters(wurm, "+1/+1"), 1);
        assert!(t.in_graveyard(P0, "Vastwood Gorger"));
        assert_eq!(triggered_from(&t, lifeline), usize::from(third));
    }
    // Two devoured together: each had the other beside it.
    let mut t = game(&["Lifeline", "Gorger Wurm"]);
    let lifeline = t.battlefield(P0, "Lifeline");
    let gorger = t.battlefield(P0, "Vastwood Gorger");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[obj(gorger), obj(bears)]);
    let wurm = cast_out(&mut t, P0, "Gorger Wurm", "RGCCC", &[]);
    assert_eq!(t.counters(wurm, "+1/+1"), 2);
    assert_eq!(triggered_from(&t, lifeline), 2);
}

#[test]
fn compost_destroyed_with_the_black_cards_and_tokens_arent_cards() {
    cr!("603.6c", "603.10", "111.7", "108.2b");
    rulesguru!(608);
    // Compost's ability triggers on cards put into a graveyard "from anywhere", so it
    // isn't a leaves-the-battlefield ability: destroyed at the same time, it doesn't
    // trigger. (If it stays, the token still isn't a card.)
    for (spell, mana, times) in [
        ("Planar Cleansing", "WWWCCC", 0),
        ("Day of Judgment", "WWCC", 1),
    ] {
        let mut t = game(&["Compost", spell]);
        let compost = t.battlefield(P0, "Compost");
        t.battlefield(P1, "Python");
        let beetle = t.battlefield(P1, "Dune Beetle");
        make_token(&mut t, beetle);
        sorcery(&mut t, P1, spell, mana, &[]);
        assert!(t.in_graveyard(P1, "Python"));
        assert_eq!(triggered_from(&t, compost), times, "{spell}");
    }
}

#[test]
fn immortal_coil_triggers_while_living_death_resolves() {
    cr!("603.8", "608.2c", "104.3e", "701.6a");
    rulesguru!(637);
    for countered in [false, true] {
        let mut t = game(&["Immortal Coil", "Living Death", "Voidslime"]);
        let coil = t.battlefield(P0, "Immortal Coil");
        t.battlefield(P0, "Lathnu Sailback");
        t.graveyard(P0, "Summit Prowler");
        sorcery(&mut t, P0, "Living Death", "BBCCC", &[]);
        assert_eq!(t.named_on_battlefield("Summit Prowler").len(), 1);
        assert!(t.in_graveyard(P0, "Lathnu Sailback"));
        assert_eq!(triggered_from(&t, coil), 1);
        assert_eq!(t.stack_len(), 1);
        if countered {
            let trigger = t.g.stack[0];
            respond(&mut t, P0, "Voidslime", "GUU", &[obj(trigger)]);
            // The graveyard isn't empty any more: it doesn't trigger again.
            assert_eq!(t.stack_len(), 0);
        }
        t.resolve_all();
        assert_eq!(t.has_lost(P0), !countered);
    }
}

#[test]
fn slimefoot_dying_with_its_saproling_had_lifelink() {
    cr!("603.10a", "113.7a", "608.2h", "702.15c", "704.3");
    rulesguru!(685);
    let mut t = game(&["Slimefoot, the Stowaway", "Deafening Clarion"]);
    t.battlefield(P0, "Slimefoot, the Stowaway");
    saproling(&mut t, P0);
    let clarion = t.hand(P0, "Deafening Clarion");
    add_mana(&mut t, P0, "RWC");
    t.cast(P0, clarion).modes(&[0, 1]).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Slimefoot, the Stowaway"));
    // 1 life from the ability and 1 from the lifelink it last had.
    assert_eq!((t.life(P0), t.life(P1)), (22, 19));
}

#[test]
fn extractor_demon_sees_a_creature_leave_with_its_owner() {
    cr!("603.6c", "800.4a", "603.10a");
    rulesguru!(824);
    supported("Extractor Demon");
    let mut t = main_phase(3);
    let demon = t.battlefield(P0, "Extractor Demon");
    t.battlefield(P1, "Silvercoat Lion");
    t.g.players[1].life = 5;
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P2)]);
    let (cards, library) = (t.graveyard_size(P2), t.library_size(P2));
    t.attack(&[(demon, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert!(t.has_lost(P1));
    assert_eq!(triggered_from(&t, demon), 1);
    assert_eq!(t.graveyard_size(P2), cards + 2);
    assert_eq!(t.library_size(P2), library - 2);
}

#[test]
fn dread_dying_face_down_is_shuffled_away_but_the_locust_god_isnt_returned() {
    cr!("603.6c", "603.10a", "708.2a", "708.9");
    rulesguru!(1015, 1016);
    supported("Ixidron");
    // (card, blocker): Dread's ability works from the graveyard, where the card is face up;
    // The Locust God's looks back at a face-down creature without abilities.
    for (card, blocker) in [("Dread", "Spined Wurm"), ("The Locust God", "Glass Golem")] {
        supported(card);
        let mut t = main_phase(2);
        let c = t.battlefield(P0, card);
        t.enter(P0, "Ixidron");
        t.resolve_all();
        assert_eq!(t.pt(c), (2, 2));
        let b = t.battlefield(P1, blocker);
        let library = t.library_size(P0);
        t.attack(&[(c, Entity::Player(P1))], &[(b, c)]);
        t.resolve_all();
        assert!(!t.on_battlefield(c));
        if card == "Dread" {
            assert_eq!(t.library_size(P0), library + 1);
            assert!(!t.in_graveyard(P0, card));
        } else {
            t.advance_to(P1, Step::Upkeep);
            assert!(t.in_graveyard(P0, card));
        }
    }
}

#[test]
fn false_demise_destroyed_with_its_creature_returns_it() {
    cr!("603.10a", "603.6e", "603.6c");
    rulesguru!(1069);
    let mut t = game(&["False Demise", "End Hostilities"]);
    let viron = t.battlefield(P0, "Flameborn Viron");
    attach_new(&mut t, P0, "False Demise", viron);
    sorcery(&mut t, P1, "End Hostilities", "WWCCC", &[]);
    assert!(t.in_graveyard(P0, "False Demise"));
    assert!(t.in_graveyard(P0, "Flameborn Viron"));
    t.resolve_all();
    let back = t.named_on_battlefield("Flameborn Viron");
    assert_eq!(back.len(), 1);
    assert_eq!(t.obj(back[0]).controller, P0);
}

#[test]
fn watcher_for_tomorrow_dying_as_it_enters() {
    cr!("704.3", "603.3b", "607.2a", "702.75a");
    rulesguru!(1099);
    // It dies before its enters ability is put on the stack with its leaves ability, in
    // the order its controller chooses. Hideaway first gets a card; the other way round
    // nothing has been exiled yet, and the card stays in exile.
    let mut hands = std::collections::BTreeSet::new();
    for order in [vec![0, 1], vec![1, 0]] {
        let mut t = game(&["Watcher for Tomorrow", "Night of Souls' Betrayal"]);
        t.battlefield(P0, "Night of Souls' Betrayal");
        stack_library(&mut t, P0, &["Forest", "Island", "Swamp", "Mountain"]);
        let library = t.library_size(P0);
        t.answer(P0, DecisionKind::Order, Answer::Indices(order));
        let w = t.hand(P0, "Watcher for Tomorrow");
        cast_for(&mut t, P0, w, "UC", &[]);
        t.resolve();
        t.settle();
        assert!(t.in_graveyard(P0, "Watcher for Tomorrow"));
        assert_eq!(t.stack_len(), 2);
        t.resolve_all();
        assert_eq!(t.library_size(P0), library - 1);
        assert_eq!(t.hand_size(P0) + t.g.exile.len(), 1);
        hands.insert(t.hand_size(P0));
    }
    assert_eq!(hands.into_iter().collect::<Vec<_>>(), [0, 1]);
}
