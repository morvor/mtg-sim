//! Situations Magic Online's patch notes name as fixed (docs/other-engines/index.tsv, source
//! `mtgo`): the notes of 2022 to mid-2023, permanents and triggered abilities.

use crate::r_p081_common::tapped;
use crate::r_p108_common::{obj, put_counters};
use crate::r_p144_common::on_top;
use crate::r_p163_common::reveals;
use crate::r_s01_common::{
    asked_since, attack_with, creatures, supported, tapped_lands, tokens, with_subtype,
};
use crate::r_s02_common::{can_play_land, create_token, destroy, target_candidates};
use crate::r_s06_common::{activate_containing, give_control, has_kw};
use crate::r_s17_common::transform;
use crate::r_s25_common::{cast_new, lands_for_cost, name_now};
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn yes_no_asked(t: &TestGame, p: PlayerId, from: usize) -> usize {
    asked_since(t, from)
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// The abilities on the stack as `p` gets priority in their `step`.
fn stacked_at(t: &mut TestGame, p: PlayerId, step: Step) -> usize {
    t.advance_to(p, step);
    t.settle();
    t.stack_len()
}

#[test]
fn a_draw_for_tapping_two_creatures_needs_two_untapped_ones() {
    cr!("608.2d", "118.12");
    supported("Raff, Weatherlight Stalwart");
    // "Whenever you cast an instant or sorcery spell, you may tap two untapped creatures you
    // control. If you do, draw a card."
    for others in [0, 1] {
        let mut t = game();
        t.battlefield(P0, "Raff, Weatherlight Stalwart");
        for _ in 0..others {
            t.battlefield(P0, "Grizzly Bears");
        }
        let hand = t.hand_size(P0);
        t.answer_yes(P0, true);
        cast_new(&mut t, P0, "Lightning Bolt", &[pl(P1)]);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + others);
        let tapped_creatures = creatures(&t, P0).iter().filter(|c| tapped(&t, **c)).count();
        assert_eq!(tapped_creatures, 2 * others);
    }
}

#[test]
fn seasoned_dungeoneer_targets_only_attacking_creatures_of_its_types() {
    cr!("115.1", "508.1m");
    supported("Seasoned Dungeoneer");
    let mut t = game();
    let dungeoneer = t.battlefield(P0, "Seasoned Dungeoneer");
    let bear = t.battlefield(P0, "Grizzly Bears");
    // A Goblin Warrior, and a Rogue that stays at home.
    let piker = t.battlefield(P0, "Goblin Piker");
    let rogue = t.battlefield(P0, "Merfolk Looter");
    assert!(t.obj_now(rogue).chars.has_subtype("Rogue"));
    let from = t.asked().len();
    attack_with(
        &mut t,
        &[(dungeoneer, pl(P1)), (bear, pl(P1)), (piker, pl(P1))],
    );
    t.settle();
    let mut offered = target_candidates(&t, P0, from)[0].clone();
    offered.sort();
    let mut expected = vec![obj(dungeoneer), obj(piker)];
    expected.sort();
    assert_eq!(offered, expected, "neither the Bears nor the Rogue at home");
}

#[test]
fn an_ability_about_other_creatures_leaves_its_source_alone() {
    cr!("611.2c");
    supported("Junkyard Genius");
    let mut t = game();
    let genius = t.battlefield(P0, "Junkyard Genius");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let myr = t.battlefield(P0, "Darksteel Myr");
    t.lands(P0, "Swamp", 2);
    t.lands(P0, "Mountain", 1);
    t.answer_choose(P0, &[obj(myr)]);
    activate_containing(&mut t, P0, genius, "Sacrifice another").unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(myr));
    assert_eq!((t.pt(genius), t.pt(bear)), ((2, 2), (3, 2)));
    assert!(has_kw(&t, bear, KeywordKind::Menace) && has_kw(&t, bear, KeywordKind::Haste));
    assert!(!has_kw(&t, genius, KeywordKind::Menace) && !has_kw(&t, genius, KeywordKind::Haste));
    // Nor is a creature that enters afterwards affected.
    let late = t.enter(P0, "Grizzly Bears");
    assert_eq!(t.pt(late), (2, 2));
    assert!(!has_kw(&t, late, KeywordKind::Menace) && !has_kw(&t, late, KeywordKind::Haste));
}

#[test]
fn one_artifact_creature_card_leaving_the_graveyard_triggers_once() {
    cr!("603.2c");
    supported("Thran Vigil");
    // "Whenever one or more artifact and/or creature cards leave your graveyard ...".
    let mut t = game();
    t.battlefield(P0, "Thran Vigil");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let card = t.graveyard(P0, "Ornithopter");
    let ooze = t.battlefield(P0, "Scavenging Ooze");
    t.lands(P0, "Forest", 1);
    t.answer_targets(P0, &[obj(card)]);
    activate_containing(&mut t, P0, ooze, "Exile target").unwrap();
    t.answer_targets(P0, &[obj(bear)]);
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 1, "one trigger");
    t.resolve_all();
    assert_eq!(t.zone(card), Zone::Exile);
    assert_eq!(t.counters(bear, "+1/+1"), 1);
}

#[test]
fn a_flash_permission_for_colorless_spells_isnt_for_lands() {
    cr!("305.1", "116.2a", "702.8a");
    supported("Liberator, Urza's Battlethopter");
    let mut t = game();
    t.battlefield(P0, "Liberator, Urza's Battlethopter");
    let land = t.hand(P0, "Forest");
    assert!(can_play_land(&mut t, P0, land));
    cast_new(&mut t, P0, "Memnite", &[]);
    assert_eq!(t.stack_len(), 1);
    assert!(!can_play_land(&mut t, P0, land));
    // Nor in another step, where a colorless spell can be cast.
    t.resolve_all();
    let memnite = t.hand(P0, "Memnite");
    t.advance_to(P0, Step::End);
    assert!(!can_play_land(&mut t, P0, land));
    assert!(crate::r_s02_common::can_cast(
        &mut t,
        P0,
        memnite,
        CastMethod::Normal
    ));
}

#[test]
fn a_cost_of_x_life_is_paid_for_a_spell_cast_from_the_graveyard() {
    cr!("601.2b", "107.3a", "702.34a", "119.4");
    supported("Vicious Rivalry");
    supported("Snapcaster Mage");
    let mut t = game();
    let rivalry = t.graveyard(P0, "Vicious Rivalry");
    let bear = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[obj(rivalry)]);
    cast_new(&mut t, P0, "Snapcaster Mage", &[]);
    t.resolve_all();
    lands_for_cost(&mut t, P0, "Vicious Rivalry");
    let rivalry = t.g.current(rivalry);
    t.cast(P0, rivalry)
        .method(CastMethod::Keyword(KeywordKind::Flashback))
        .x(2)
        .go();
    assert_eq!(t.life(P0), 18);
    t.resolve_all();
    assert!(!t.on_battlefield(bear) && t.on_battlefield(giant));
    assert_eq!(t.zone(rivalry), Zone::Exile);
}

#[test]
fn nothing_is_revealed_when_the_sacrifice_is_declined() {
    cr!("118.12", "608.2c", "701.20a");
    supported("Kethek, Crucible Goliath");
    for sacrifice in [false, true] {
        let mut t = game();
        t.battlefield(P0, "Kethek, Crucible Goliath");
        let giant = t.battlefield(P0, "Hill Giant");
        let lib = on_top(&mut t, P0, &["Forest", "Grizzly Bears", "Swamp"]);
        assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
        t.answer_yes(P0, sacrifice);
        t.answer_choose(P0, &[obj(giant)]);
        t.resolve_all();
        assert_eq!(t.on_battlefield(giant), !sacrifice);
        assert_eq!(t.on_battlefield(lib[1]), sacrifice);
        let revealed = if sacrifice { &lib[..2] } else { &[] };
        assert_eq!(reveals(&t, P0), revealed);
        if !sacrifice {
            // The library is as it was: Forest is still on top.
            let top = t.g.player(P0).library.last().copied().unwrap();
            assert_eq!(top, t.g.current(lib[0]));
        }
    }
}

#[test]
fn ria_ivors_mites_cant_block() {
    cr!("509.1b", "615.5");
    supported("Ria Ivor, Bane of Bladehold");
    let mut t = game();
    t.battlefield(P0, "Ria Ivor, Bane of Bladehold");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[obj(bear)]);
    t.attack(&[(bear, pl(P1))], &[]);
    t.resolve_all();
    let mites = with_subtype(&t, P0, "Mite");
    assert_eq!((mites.len(), t.life(P1)), (2, 20));
    assert!(mites.iter().all(|m| has_kw(&t, *m, KeywordKind::Toxic)));
    let attacker = t.battlefield(P1, "Hill Giant");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(attacker, pl(P0))]);
    assert!(mites.iter().all(|m| !t.g.can_block(*m, attacker)));
    assert!(t.g.can_block(bear, attacker));
}

#[test]
fn an_oil_counter_ability_doesnt_work_from_the_graveyard() {
    cr!("113.6", "122.2");
    supported("Atraxa's Skitterfang");
    for on_battlefield in [true, false] {
        let mut t = game();
        let fang = t.enter(P0, "Atraxa's Skitterfang");
        t.resolve_all();
        assert_eq!(t.counters(fang, "oil"), 3);
        if !on_battlefield {
            t.g.sacrifice(t.g.current(fang), P0);
            t.settle();
            assert!(t.in_graveyard(P0, "Atraxa's Skitterfang"));
            assert_eq!(t.counters(fang, "oil"), 0);
        }
        let triggers = on_battlefield as usize;
        assert_eq!(stacked_at(&mut t, P0, Step::BeginningOfCombat), triggers);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(yes_no_asked(&t, P0, from), triggers);
    }
}

#[test]
fn churning_reservoir_targets_another_nontoken_artifact_or_creature() {
    cr!("115.1d", "603.3d");
    supported("Churning Reservoir");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Churning Reservoir");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let relic = t.battlefield(P0, "Darksteel Ingot");
    create_token(&mut t, P0, "Goblin");
    t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::End);
    let from = t.asked().len();
    t.advance_to(P0, Step::Upkeep);
    t.answer_targets(P0, &[obj(relic)]);
    t.settle();
    let mut offered = target_candidates(&t, P0, from)[0].clone();
    offered.sort();
    let mut expected = vec![obj(bear), obj(relic)];
    expected.sort();
    assert_eq!(offered, expected);
    t.resolve_all();
    assert_eq!(t.counters(relic, "oil"), 1);
    // With no such permanent the ability is removed from the stack.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Churning Reservoir");
    create_token(&mut t, P0, "Goblin");
    t.set_step(P1, Step::End);
    assert_eq!(stacked_at(&mut t, P0, Step::Upkeep), 0);
}

#[test]
fn moon_circuit_hacker_discards_only_after_the_turn_it_entered() {
    cr!("608.2c", "702.49a");
    supported("Moon-Circuit Hacker");
    // On the battlefield since an earlier turn: draw, then discard.
    let mut t = game();
    let hacker = t.battlefield(P0, "Moon-Circuit Hacker");
    t.advance_to(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    let kept = t.hand(P0, "Hill Giant");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_choose_moved(P0, &[obj(kept)]);
    t.attack(&[(hacker, pl(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
    assert!(t.in_graveyard(P0, "Hill Giant"));
    // Entered with ninjutsu this turn: no discard.
    let mut t = game();
    let bear = t.battlefield(P0, "Grizzly Bears");
    let hacker = t.hand(P0, "Moon-Circuit Hacker");
    t.lands(P0, "Island", 1);
    attack_with(&mut t, &[(bear, pl(P1))]);
    t.advance_to(P0, Step::DeclareBlockers);
    t.answer_choose(P0, &[obj(bear)]);
    activate_containing(&mut t, P0, hacker, "Ninjutsu").unwrap();
    t.resolve();
    assert!(t.on_battlefield(hacker));
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::EndOfCombat);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(t.graveyard_size(P0), 0);
}

#[test]
fn a_ninja_exiles_something_as_its_keyword_counter_is_removed() {
    cr!("603.12", "122.1b");
    for (name, counter, keyword, theirs) in [
        (
            "Biting-Palm Ninja",
            "menace",
            KeywordKind::Menace,
            "Hill Giant",
        ),
        (
            "Kappa Tech-Wrecker",
            "deathtouch",
            KeywordKind::Deathtouch,
            "Darksteel Ingot",
        ),
    ] {
        supported(name);
        let mut t = game();
        let ninja = t.enter(P0, name);
        t.resolve_all();
        t.g.objects[ninja.0 as usize].summoning_sick = false;
        assert_eq!(t.counters(ninja, counter), 1);
        assert!(has_kw(&t, ninja, keyword), "{name}");
        let card = if counter == "menace" {
            t.hand(P1, "Forest");
            t.hand(P1, theirs)
        } else {
            t.battlefield(P1, theirs)
        };
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[obj(card)]);
        t.answer_choose(P0, &[obj(card)]);
        t.attack(&[(ninja, pl(P1))], &[]);
        t.resolve_all();
        assert_eq!(t.counters(ninja, counter), 0, "{name}");
        assert!(!has_kw(&t, ninja, keyword), "{name}");
        assert_eq!(t.zone(card), Zone::Exile, "{name}");
    }
}

#[test]
fn igneous_elemental_targets_only_creatures() {
    cr!("115.1d", "109.2");
    supported("Igneous Elemental");
    let mut t = game();
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Darksteel Ingot");
    t.battlefield(P1, "Chandra, Pyromaster");
    let from = t.asked().len();
    let elemental = t.enter(P0, "Igneous Elemental");
    t.settle();
    let mut offered = target_candidates(&t, P0, from)[0].clone();
    offered.sort();
    let mut expected = vec![obj(bear), obj(elemental)];
    expected.sort();
    assert_eq!(offered, expected, "no player and no planeswalker");
}

#[test]
fn tokens_that_entered_tapped_untap_in_their_controllers_untap_step() {
    cr!("502.3", "707.2");
    supported("Skyclave Relic");
    let mut t = game();
    t.lands(P0, "Wastes", 6);
    let relic = t.hand(P0, "Skyclave Relic");
    t.cast(P0, relic).kicked(true).go();
    t.resolve_all();
    let copies = tokens(&t, P0);
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|c| name_now(&t, *c) == "Skyclave Relic"));
    assert!(copies.iter().all(|c| tapped(&t, *c)));
    t.advance_to(P0, Step::Upkeep);
    assert!(copies.iter().all(|c| !tapped(&t, *c)));
}

#[test]
fn a_token_returned_to_a_hand_cant_be_discarded() {
    cr!("111.6", "111.7", "111.8", "704.5d", "701.9a");
    supported("Recoil");
    // "Return target permanent to its owner's hand. Then that player discards a card."
    for cards_in_hand in [0, 1] {
        let mut t = game();
        let token = create_token(&mut t, P1, "Goblin");
        if cards_in_hand == 1 {
            t.hand(P1, "Hill Giant");
        }
        let from = t.asked().len();
        cast_new(&mut t, P0, "Recoil", &[obj(token)]);
        t.resolve_all();
        for (_, d) in asked_since(&t, from) {
            if let Decision::ChooseEntities { candidates, .. } = d {
                assert!(!candidates.contains(&obj(t.g.current(token))));
            }
        }
        assert!(!t.on_battlefield(token));
        assert_eq!(t.hand_size(P1), 0);
        assert_eq!(t.graveyard_size(P1), cards_in_hand);
    }
}

#[test]
fn what_a_spell_does_if_it_was_kicked_is_only_done_then() {
    cr!("702.33d", "702.33e", "115.1");
    supported("Phyrexian Espionage");
    for kicked in [false, true] {
        let mut t = game();
        t.hand(P1, "Hill Giant");
        t.lands(P0, "Island", 3);
        t.lands(P0, "Swamp", 2);
        let card = t.hand(P0, "Phyrexian Espionage");
        t.cast(P0, card).kicked(kicked).go();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 2);
        assert_eq!(t.hand_size(P1), 1 - kicked as usize);
    }
    supported("Rona's Vortex");
    for kicked in [false, true] {
        let mut t = game();
        let mine = t.battlefield(P0, "Grizzly Bears");
        let theirs = t.battlefield(P1, "Hill Giant");
        t.lands(P0, "Swamp", 4);
        t.lands(P0, "Island", 1);
        let from = t.asked().len();
        let card = t.hand(P0, "Rona's Vortex");
        t.cast(P0, card).kicked(kicked).target(theirs).go();
        let offered = target_candidates(&t, P0, from).concat();
        assert!(offered.contains(&obj(theirs)) && !offered.contains(&obj(mine)));
        t.resolve_all();
        let to = if kicked {
            Zone::Library(P1)
        } else {
            Zone::Hand(P1)
        };
        assert_eq!(t.zone(theirs), to);
    }
}

#[test]
fn an_emblems_enters_ability_isnt_a_permanents() {
    cr!("114.4", "114.5", "603.2");
    supported("Elesh Norn, Mother of Machines");
    supported("Huatli, Radiant Champion");
    // The emblem: "Whenever a creature you control enters, you may draw a card." An emblem is
    // no permanent: an opponent's Elesh Norn doesn't stop it and its owner's doesn't double it.
    // P0's Soul Warden ("Whenever another creature enters, you gain 1 life.") is one.
    for (norn, warden) in [(P0, 2), (P1, 0)] {
        let mut t = game();
        let huatli = t.battlefield(P0, "Huatli, Radiant Champion");
        put_counters(&mut t, huatli, "loyalty", 8);
        activate_containing(&mut t, P0, huatli, "emblem").unwrap();
        t.resolve_all();
        t.battlefield(norn, "Elesh Norn, Mother of Machines");
        t.battlefield(P0, "Soul Warden");
        let hand = t.hand_size(P0);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.enter(P0, "Grizzly Bears");
        t.settle();
        assert_eq!(t.stack_len(), 1 + warden, "Elesh Norn is {norn}'s");
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 1);
        assert_eq!(t.life(P0), 20 + warden as i32);
    }
}

#[test]
fn a_targeting_trigger_resolves_after_its_source_is_destroyed() {
    cr!("113.7a", "603.3");
    supported("Venerated Rotpriest");
    let mut t = game();
    let priest = t.battlefield(P0, "Venerated Rotpriest");
    t.answer_targets(P0, &[pl(P1)]);
    cast_new(&mut t, P1, "Lightning Bolt", &[obj(priest)]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    destroy(&mut t, priest);
    t.resolve_all();
    assert_eq!(crate::r_p081_common::player_counters(&t, P1, "poison"), 1);
}

#[test]
fn x_cards_as_an_additional_cost_are_as_many_as_the_mana_paid_for_x() {
    cr!("107.3a", "601.2b", "601.2h");
    supported("Skeletal Scrying");
    supported("Abandon Hope");
    let mut t = game();
    let gy: Vec<_> = (0..3).map(|_| t.graveyard(P0, "Forest")).collect();
    t.lands(P0, "Swamp", 3);
    let card = t.hand(P0, "Skeletal Scrying");
    t.answer_choose(P0, &[obj(gy[0]), obj(gy[1])]);
    t.cast(P0, card).x(2).go();
    let exiled = gy.iter().filter(|c| t.zone(**c) == Zone::Exile).count();
    assert_eq!(exiled, 2);
    assert_eq!(tapped_lands(&t, P0), 3);
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (2, 18));

    let mut t = game();
    for _ in 0..3 {
        t.hand(P0, "Forest");
    }
    let theirs: Vec<_> = ["Hill Giant", "Grizzly Bears", "Forest"]
        .iter()
        .map(|n| t.hand(P1, n))
        .collect();
    t.lands(P0, "Swamp", 4);
    let card = t.hand(P0, "Abandon Hope");
    t.cast(P0, card).x(2).target(P1).go();
    assert_eq!(t.hand_size(P0), 1, "two cards discarded as a cost");
    assert_eq!(tapped_lands(&t, P0), 4);
    t.answer_choose(P0, &[obj(theirs[0]), obj(theirs[1])]);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 1);
    assert_eq!(t.zone(theirs[2]), Zone::Hand(P1));
}

#[test]
fn only_the_back_face_of_ratchet_is_limited_to_once_each_turn() {
    cr!("603.2", "603.12", "712.6c", "712.6d");
    supported("Ratchet, Field Medic");
    // "Whenever you gain life, you may convert Ratchet." triggers each time.
    let mut t = game();
    let ratchet = t.battlefield(P0, "Ratchet, Field Medic");
    for _ in 0..2 {
        let from = t.asked().len();
        t.g.gain_life(P0, 1);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, false);
        t.resolve_all();
        assert_eq!(yes_no_asked(&t, P0, from), 1);
        assert_eq!(name_now(&t, ratchet), "Ratchet, Field Medic");
    }
    // Its back face: "This ability triggers only once each turn."
    transform(&mut t, ratchet);
    assert_eq!(name_now(&t, ratchet), "Ratchet, Rescue Racer");
    for triggers in [1, 0] {
        let rock = t.battlefield(P0, "Mind Stone");
        destroy(&mut t, rock);
        t.settle();
        assert_eq!(t.stack_len(), triggers);
        t.resolve_all();
        if triggers == 1 {
            assert_eq!(name_now(&t, ratchet), "Ratchet, Field Medic");
            // The front face's ability isn't limited by it.
            t.g.gain_life(P0, 1);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.answer_yes(P0, false);
            t.resolve_all();
            transform(&mut t, ratchet);
        }
        assert_eq!(name_now(&t, ratchet), "Ratchet, Rescue Racer");
    }
    // "When you do, return target artifact card with mana value less than or equal to the
    // amount of life you gained this turn": all of it, here 1 and 2.
    let mut t = game();
    let ratchet = t.battlefield(P0, "Ratchet, Field Medic");
    let [manalith, archive] = ["Manalith", "Hedron Archive"].map(|n| t.graveyard(P0, n));
    for (life, convert) in [(1, false), (2, true)] {
        t.g.gain_life(P0, life);
        t.answer_yes(P0, convert);
        t.resolve_all();
    }
    assert_eq!(name_now(&t, ratchet), "Ratchet, Rescue Racer");
    assert_eq!(target_candidates(&t, P0, 0), [vec![obj(manalith)]]);
    assert!(t.on_battlefield(manalith) && tapped(&t, manalith));
    assert_eq!(t.zone(archive), Zone::Graveyard(P0));
}

#[test]
fn megatron_converts_in_each_of_your_turns() {
    cr!("701.28a", "603.2b");
    supported("Megatron, Tyrant");
    let mut t = game();
    let megatron = t.battlefield(P0, "Megatron, Tyrant");
    for turn in 0..2 {
        t.answer_yes(P0, true);
        assert_eq!(stacked_at(&mut t, P0, Step::PostcombatMain), 1);
        t.resolve_all();
        assert_eq!(name_now(&t, megatron), "Megatron, Destructive Force");
        if turn == 0 {
            transform(&mut t, megatron);
            assert_eq!(name_now(&t, megatron), "Megatron, Tyrant");
            t.advance_to(P1, Step::Upkeep);
        }
    }
}

#[test]
fn a_battle_put_onto_the_battlefield_works_as_a_cast_one() {
    cr!("310.4b", "310.9a", "310.12a", "310.12b");
    supported("Nezumi Freewheeler");
    supported("Invasion of Gobakhan");
    supported("Felidar Guardian");
    for from_exile in [false, true] {
        let mut t = game();
        let rat = t.battlefield(P0, "Nezumi Freewheeler");
        let battle = if from_exile {
            // Felidar Guardian: "you may exile another target permanent you control, then
            // return that card to the battlefield under its owner's control."
            let battle = t.enter(P0, "Invasion of Gobakhan");
            t.resolve_all();
            crate::r_s06_common::damage(&mut t, rat, 2, battle);
            assert_eq!(t.counters(battle, "defense"), 1);
            t.answer_targets(P0, &[obj(battle)]);
            t.answer_yes(P0, true);
            t.enter(P0, "Felidar Guardian");
            battle
        } else {
            let battle = t.graveyard(P1, "Invasion of Gobakhan");
            t.lands(P0, "Plains", 6);
            activate_containing(&mut t, P0, rat, "Transform").unwrap();
            t.answer_targets(P0, &[obj(battle)]);
            battle
        };
        t.resolve_all();
        assert!(t.on_battlefield(battle));
        assert_ne!(t.g.current(battle), battle);
        assert_eq!(t.obj_now(battle).controller, P0);
        let id = t.g.current(battle);
        assert_eq!(mtg_engine::battle::protector(&t.g, id), Some(P1));
        let defense = t.counters(battle, "defense");
        assert_eq!(defense, 3);
        // Its last defense counter removed: P0 may cast it transformed, though P1 owns the one
        // from the graveyard.
        t.answer_yes(P0, true);
        crate::r_s06_common::damage(&mut t, rat, defense as i32, battle);
        t.resolve_all();
        let shield = t.g.current(battle);
        assert!(t.on_battlefield(shield));
        assert_eq!(name_now(&t, shield), "Lightshield Array");
        assert_eq!(t.obj_now(shield).controller, P0);
    }
}

#[test]
fn a_double_faced_permanent_counts_as_what_it_was_on_the_battlefield() {
    cr!("608.2i", "712.6d", "701.53a");
    supported("Sunfall");
    // Reflection of Kiki-Jiki was a creature, its front face is a Saga; Growing Rites of
    // Itlimoc's back face is a land.
    let mut t = game();
    let fable = t.battlefield(P1, "Fable of the Mirror-Breaker");
    transform(&mut t, fable);
    assert_eq!(name_now(&t, fable), "Reflection of Kiki-Jiki");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Fable of the Mirror-Breaker");
    cast_new(&mut t, P0, "Sunfall", &[]);
    t.resolve_all();
    assert_eq!(t.zone(fable), Zone::Exile);
    let incubators = with_subtype(&t, P0, "Incubator");
    assert_eq!(incubators.len(), 1);
    assert_eq!(t.counters(incubators[0], "+1/+1"), 2);
}

#[test]
fn a_token_is_sacrificed_though_the_permanent_that_made_it_changed_controllers() {
    cr!("603.7e", "701.21a");
    supported("Fable of the Mirror-Breaker");
    let mut t = game();
    let kiki = t.battlefield(P0, "Fable of the Mirror-Breaker");
    transform(&mut t, kiki);
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Wastes", 1);
    t.answer_targets(P0, &[obj(bear)]);
    activate_containing(&mut t, P0, kiki, "Create a token").unwrap();
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 1);
    give_control(&mut t, kiki, P1);
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 0);
}

#[test]
fn a_cost_that_gives_an_opponent_life_lets_you_choose_which() {
    cr!("118.9", "702.47a");
    interp!("controller-picks-the-choosing-opponent");
    supported("Invigorate");
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Forest", 1);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let card = t.hand(P0, "Invigorate");
    let method =
        t.g.legal_actions(P0)
            .iter()
            .find_map(|a| match a {
                mtg_engine::decision::Action::Cast { card: c, method } if *c == card => {
                    Some(method.clone())
                }
                _ => None,
            })
            .expect("castable without its mana cost");
    t.answer_choose(P0, &[pl(P2)]);
    t.cast(P0, card).method(method).target(bear).go();
    assert_eq!((t.life(P1), t.life(P2)), (20, 23));
    t.resolve_all();
    assert_eq!(t.pt(bear), (6, 6));
    // A splice cost too: "Splice onto Arcane—An opponent gains 5 life."
    supported("Roar of Jukai");
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 1);
    t.hand(P0, "Roar of Jukai");
    let mists = t.hand(P0, "Reach Through Mists");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer_choose(P0, &[pl(P2)]);
    t.cast(P0, mists).go();
    assert_eq!((t.life(P1), t.life(P2)), (20, 25));
}

#[test]
fn aegar_doesnt_trigger_on_damage_that_isnt_excess() {
    cr!("120.10");
    supported("Aegar, the Freezing Flame");
    for (attacker, draws) in [("Hill Giant", 0), ("Grizzly Bears", 1)] {
        let mut t = TestGame::new(2);
        let aegar = t.battlefield(P0, "Aegar, the Freezing Flame");
        let a = t.battlefield(P1, attacker);
        t.set_step(P1, Step::PrecombatMain);
        let hand = t.hand_size(P0);
        t.attack(&[(a, pl(P0))], &[(aegar, a)]);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + draws, "{attacker}");
    }
}

#[test]
fn muldrotha_lets_a_battle_be_cast_from_the_graveyard() {
    cr!("110.4", "110.4b", "310.1");
    supported("Muldrotha, the Gravetide");
    let mut t = game();
    t.battlefield(P0, "Muldrotha, the Gravetide");
    t.lands(P0, "Plains", 6);
    let can = |t: &mut TestGame, c: ObjectId| {
        t.g.turn.priority = Some(P0);
        t.g.recompute();
        t.g.legal_actions(P0)
            .iter()
            .any(|a| matches!(a, mtg_engine::decision::Action::Cast { card, .. } if *card == c))
    };
    let one = t.graveyard(P0, "Invasion of Gobakhan");
    let two = t.graveyard(P0, "Invasion of Gobakhan");
    let creature = t.graveyard(P0, "Savannah Lions");
    assert!(can(&mut t, one) && can(&mut t, two) && can(&mut t, creature));
    t.answer_targets(P0, &[pl(P1)]);
    t.cast(P0, one).go();
    t.resolve_all();
    assert!(t.on_battlefield(one));
    // One battle spell each turn; the creature spell is still to be cast.
    assert!(!can(&mut t, two) && can(&mut t, creature));
}

#[test]
fn living_end_doesnt_return_a_battle_with_a_creature_on_its_back() {
    cr!("712.6a", "109.2a");
    supported("Living End");
    let mut t = game();
    let battle = t.graveyard(P0, "Invasion of Ikoria");
    let giant = t.graveyard(P0, "Hill Giant");
    let card = t.custom(P0, (*card("Living End")).clone(), Zone::Exile);
    t.g.add_counters(obj(card), "time", 1, None);
    t.advance_to(P1, Step::End);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    assert_eq!(t.zone(battle), Zone::Graveyard(P0));
}
