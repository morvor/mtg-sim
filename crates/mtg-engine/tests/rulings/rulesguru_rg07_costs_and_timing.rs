//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-07), in our own
//! words: what may pay for a spell or an ability, when it's too late to respond, and when a
//! triggered ability's targets and choices are made (CR 601-603).

use crate::r_residue_counters_common::{obj, stack_library};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_borrowed_once_each_turn_ability_is_new_once_its_card_was_drawn_and_put_back() {
    cr!("400.7", "602.5b", "121.2");
    rulesguru!(555);
    let mut t = game(&["Skill Borrower", "Chronatog", "Dream Cache"]);
    let borrower = t.battlefield(P0, "Skill Borrower");
    let cards = stack_library(&mut t, P0, &["Chronatog", "Island", "Swamp", "Plains"]);
    activate_containing(&mut t, P0, borrower, "+3/+3").expect("the first time");
    t.resolve_all();
    assert_eq!(t.pt(borrower), (4, 6));
    assert!(activate_containing(&mut t, P0, borrower, "+3/+3").is_err());
    let cache = t.hand(P0, "Dream Cache");
    let moved: Vec<Entity> = cards[..2].iter().map(|c| obj(*c)).collect();
    t.answer_choose_moved(P0, &moved);
    cast_for(&mut t, P0, cache, "UCC", &[]);
    // The Chronatog on top of the Island.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.resolve_all();
    let top = t.g.library_top(P0).unwrap();
    assert_eq!(t.obj_now(top).chars.name, "Chronatog");
    activate_containing(&mut t, P0, borrower, "+3/+3").expect("again");
    t.resolve_all();
    assert_eq!(t.pt(borrower), (7, 9));
}

#[test]
fn molten_tail_masticore_sacrificed_for_mana_is_exiled_for_its_own_ability() {
    cr!("601.2g", "601.2h", "602.2b", "113.7a");
    interp!("default-cost-helpers");
    rulesguru!(3126);
    let mut t = game(&["Phyrexian Altar", "Molten-Tail Masticore"]);
    t.battlefield(P0, "Phyrexian Altar");
    let masticore = t.battlefield(P0, "Molten-Tail Masticore");
    // Without the fourth mana the Altar has to make, there's no creature card to exile.
    assert_eq!(t.graveyard_size(P0), 0);
    add_mana(&mut t, P0, "CCC");
    activate_containing_at(&mut t, P0, masticore, "4 damage", &[Entity::Player(P1)]).unwrap();
    assert!(t.in_exile("Molten-Tail Masticore"));
    t.resolve_all();
    assert_eq!(t.life(P1), 16);

    // The card has to reach the graveyard.
    let mut t = game(&["Phyrexian Altar", "Molten-Tail Masticore"]);
    t.battlefield(P0, "Phyrexian Altar");
    t.battlefield(P1, "Rest in Peace");
    let masticore = t.battlefield(P0, "Molten-Tail Masticore");
    add_mana(&mut t, P0, "CCCC");
    let to = [Entity::Player(P1)];
    assert!(activate_containing_at(&mut t, P0, masticore, "4 damage", &to).is_err());
    assert!(t.on_battlefield(masticore));

    // Another creature does as well, sacrificed though the mana was there already; a token
    // is no card.
    for token in [false, true] {
        let mut t = game(&["Ashnod's Altar", "Molten-Tail Masticore"]);
        t.battlefield(P0, "Ashnod's Altar");
        let masticore = t.battlefield(P0, "Molten-Tail Masticore");
        make_token(&mut t, masticore);
        let bears = t.battlefield(P0, "Grizzly Bears");
        if token {
            make_token(&mut t, bears);
        }
        add_mana(&mut t, P0, "CCCC");
        let r = activate_containing_at(&mut t, P0, masticore, "4 damage", &to);
        assert_eq!(r.is_ok(), !token);
        assert_eq!(t.on_battlefield(bears), token);
        assert!(t.on_battlefield(masticore));
        assert_eq!(t.in_exile("Grizzly Bears"), !token);
    }
}

#[test]
fn affinity_counts_an_artifact_then_sacrificed_for_mana() {
    cr!("601.2f", "601.2g", "702.41a");
    rulesguru!(3236, 6619);
    let mut t = game(&["Lotus Bloom", "Frogmite"]);
    t.battlefield(P0, "Lotus Bloom");
    let frogmite = t.hand(P0, "Frogmite");
    t.cast(P0, frogmite).go();
    assert!(t.in_graveyard(P0, "Lotus Bloom"));
    t.resolve_all();
    assert!(t.on_battlefield(frogmite));

    let mut t = game(&["Lotus Petal", "Emry, Lurker of the Loch"]);
    t.battlefield(P0, "Lotus Petal");
    t.battlefield(P0, "Lotus Petal");
    let emry = t.hand(P0, "Emry, Lurker of the Loch");
    t.cast(P0, emry).go();
    // {2}{U} less {2}: one Petal is left.
    assert_eq!(t.named_on_battlefield("Lotus Petal").len(), 1);
    t.resolve_all();
    assert!(t.on_battlefield(emry));
}

#[test]
fn extus_targets_before_buried_alive_resolves() {
    cr!("603.3d", "601.2i");
    rulesguru!(4488);
    let mut t = game(&["Buried Alive", "Extus, Oriq Overlord", "Warren Torchmaster"]);
    t.battlefield(P0, "Extus, Oriq Overlord");
    stack_library(&mut t, P0, &["Warren Torchmaster"]);
    let buried = t.hand(P0, "Buried Alive");
    cast_for(&mut t, P0, buried, "BCC", &[]);
    t.settle();
    // No creature card is in the graveyard: the ability is removed from the stack.
    assert_eq!(waiting(&t), 0);
    let torch = t.g.library_top(P0).unwrap();
    t.answer_choose(P0, &[obj(torch)]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Warren Torchmaster"));
    assert!(!t.in_hand(P0, "Warren Torchmaster"));
}

#[test]
fn life_lost_to_a_mana_ability_is_too_late_for_spectacle() {
    cr!("702.137a", "601.2b", "601.2g");
    ruling!(
        "Rafter Demon",
        "Spectacle doesn't change when you can cast the spell"
    );
    rulesguru!(4763);
    let spectacle = CastMethod::Keyword(KeywordKind::Spectacle);
    for before in [false, true] {
        let mut t = game(&["Rafter Demon", "Cryptolith Fragment"]);
        let fragment = t.battlefield(P0, "Cryptolith Fragment");
        t.lands(P0, "Swamp", 2);
        t.lands(P0, "Mountain", 2);
        let demon = t.hand(P0, "Rafter Demon");
        if before {
            // Activated first, the mana ability has made the opponent lose life.
            t.activate(P0, fragment, 0, &[]).unwrap();
            assert_eq!(t.life(P1), 19);
        }
        let cast = t.cast(P0, demon).method(spectacle.clone()).try_go();
        assert_eq!(cast.is_ok(), before);
        assert_eq!(t.life(P1), if before { 19 } else { 20 });
    }
}

#[test]
fn cornered_market_stops_the_casting_before_anything_is_sacrificed() {
    cr!("601.3", "601.2e", "601.2h");
    rulesguru!(5428);
    let mut t = game(&["Arbiter of Woe", "Cornered Market"]);
    let first = t.battlefield(P0, "Arbiter of Woe");
    t.battlefield(P1, "Cornered Market");
    let second = t.hand(P0, "Arbiter of Woe");
    add_mana(&mut t, P0, "BBCCCC");
    t.answer_choose(P0, &[obj(first)]);
    assert!(t.cast(P0, second).try_go().is_err());
    assert!(t.on_battlefield(first));
    // Only Cornered Market prohibited it.
    let mut t = game(&["Arbiter of Woe"]);
    let first = t.battlefield(P0, "Arbiter of Woe");
    let second = t.hand(P0, "Arbiter of Woe");
    add_mana(&mut t, P0, "BBCCCC");
    t.answer_choose(P0, &[obj(first)]);
    t.cast(P0, second).go();
    assert!(!t.on_battlefield(first));
}

#[test]
fn geist_trappers_enters_before_answered_prayers_is_a_creature() {
    cr!("702.95a", "603.4", "603.6a");
    rulesguru!(5500);
    let mut t = game(&["Geist Trappers", "Answered Prayers"]);
    let prayers = t.battlefield(P0, "Answered Prayers");
    let from = t.asked().len();
    let trappers = cast_out(&mut t, P0, "Geist Trappers", "GCCCC", &[]);
    assert_eq!(t.life(P0), 21);
    assert_eq!(t.pt(prayers), (3, 3));
    assert_eq!(
        asked_of(&t, P0, from, |d| matches!(d, Decision::YesNo { .. })),
        0
    );
    assert!(!has(&mut t, trappers, KeywordKind::Reach));
    assert!(!has(&mut t, prayers, KeywordKind::Reach));
}

#[test]
fn lifelink_and_vampiric_link_each_gain_life() {
    cr!("702.15b", "702.15e", "119.3", "603.2");
    rulesguru!(5520);
    let mut t = game(&["Charity Extractor", "Vampiric Link"]);
    let extractor = t.battlefield(P0, "Charity Extractor");
    attach_new(&mut t, P0, "Vampiric Link", extractor);
    let power = t.pt(extractor).0;
    t.attack(&[(extractor, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - power);
    assert_eq!(t.life(P0), 20 + 2 * power);
}

#[test]
fn harsh_mentor_sees_an_ability_activated_by_a_heliod_that_was_no_creature_then() {
    cr!("602.2b", "601.2h", "603.2", "700.5");
    rulesguru!(5597);
    let mut t = game(&[
        "Harsh Mentor",
        "Phyrexian Altar",
        "Divinity of Pride",
        "Heliod, God of the Sun",
    ]);
    t.battlefield(P1, "Harsh Mentor");
    t.battlefield(P0, "Phyrexian Altar");
    let divinity = t.battlefield(P0, "Divinity of Pride");
    let heliod = t.battlefield(P0, "Heliod, God of the Sun");
    assert_eq!(types(&mut t, heliod), "Creature Enchantment — God");
    add_mana(&mut t, P0, "WCC");
    t.answer_choose(P0, &[obj(divinity)]);
    activate_containing(&mut t, P0, heliod, "Cleric").unwrap();
    t.settle();
    assert!(!t.on_battlefield(divinity));
    assert!(!types(&mut t, heliod).contains("Creature"));
    // Once the ability is activated Heliod is only an enchantment.
    assert_eq!(waiting(&t), 0);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);

    // While Heliod stays a creature, the Mentor does trigger.
    add_mana(&mut t, P0, "WWCC");
    t.battlefield(P0, "Divinity of Pride");
    activate_containing(&mut t, P0, heliod, "Cleric").unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 18);
}

#[test]
fn lifeline_and_the_token_phyrexian_rebirth_makes_afterwards() {
    cr!("603.4", "608.2c", "603.10a");
    ruling!(
        "Phyrexian Rebirth",
        "won't be put onto the stack until after Phyrexian Rebirth finishes resolving"
    );
    interp!("lookback-intervening-if-sees-the-board-before");
    rulesguru!(5601);
    let mut t = game(&["Lifeline", "Phyrexian Rebirth"]);
    t.battlefield(P0, "Lifeline");
    t.battlefield(P0, "Moss Monster");
    t.battlefield(P0, "Moss Monster");
    sorcery(&mut t, P1, "Phyrexian Rebirth", "WWCCCC", &[]);
    assert_eq!(token_names(&t, P1).len(), 1);
    // Immediately before the event each had the other beside it, and the token is there as
    // the abilities resolve.
    assert_eq!(waiting(&t), 2);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Moss Monster").len(), 2);
}

#[test]
fn isshin_doesnt_double_an_ability_that_only_asks_whether_you_attacked() {
    cr!("603.2d", "603.4");
    ruling!(
        "Isshin, Two Heavens as One",
        "affects only triggered abilities with conditions that are directly related to attacking"
    );
    rulesguru!(6358);
    let mut t = game(&["Isshin, Two Heavens as One", "Deadeye Rig-Hauler"]);
    let isshin = t.battlefield(P0, "Isshin, Two Heavens as One");
    t.attack(&[(isshin, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    let hauler = t.hand(P0, "Deadeye Rig-Hauler");
    cast_for(&mut t, P0, hauler, "UCCC", &[]);
    t.resolve();
    t.settle();
    assert_eq!(waiting(&t), 1);
}

#[test]
fn shrapnel_slinger_may_sacrifice_with_nothing_to_destroy() {
    cr!("603.12", "603.3d", "608.2c");
    rulesguru!(6432);
    let mut t = game(&["Shrapnel Slinger", "Stangg"]);
    let stangg = t.battlefield(P0, "Stangg");
    let slinger = t.hand(P0, "Shrapnel Slinger");
    cast_for(&mut t, P0, slinger, "RC", &[]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(stangg)]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Stangg"));
    assert!(t.on_battlefield(slinger));
}

#[test]
fn the_back_face_of_a_defeated_siege_is_there_for_rankle_and_torbrans_trigger() {
    cr!("310.12b", "603.3b", "608.2g", "700.2b");
    rulesguru!(6456);
    // Both triggers are P0's, who orders them: with the Siege's own on top the Regisaur is
    // there in time, with it at the bottom Rankle and Torbran are the only creature.
    let run = |order: Vec<usize>| {
        let mut t = game(&["Invasion of Ixalan", "Rankle and Torbran"]);
        t.answer_choose(P0, &[Entity::Player(P1)]);
        let siege = t.enter(P0, "Invasion of Ixalan");
        t.resolve_all();
        let have = t.counters(siege, "defense");
        t.g.remove_counters(Entity::Object(siege), "defense", have - 1);
        t.settle();
        let rankle = t.battlefield(P0, "Rankle and Torbran");
        t.answer(P0, DecisionKind::Order, Answer::Indices(order));
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        t.answer(P0, DecisionKind::YesNo, Answer::Bool(true));
        t.attack(&[(rankle, Entity::Object(siege))], &[]);
        let regisaur = t.named_on_battlefield("Belligerent Regisaur");
        (t.on_battlefield(rankle), regisaur.len(), t)
    };
    let results = [run(vec![0, 1]), run(vec![1, 0])];
    // The order in which the Regisaur came in time: P0 had it to sacrifice.
    let chosen: Vec<bool> = results
        .iter()
        .map(|(_, _, t)| offered_regisaur(t))
        .collect();
    assert!(
        chosen.contains(&true) && chosen.contains(&false),
        "{chosen:?}"
    );
}

/// Whether P0 was offered Belligerent Regisaur to sacrifice.
fn offered_regisaur(t: &TestGame) -> bool {
    t.asked().iter().any(|(p, d)| match d {
        Decision::ChooseEntities { candidates, .. } => {
            *p == P0
                && candidates.iter().any(|c| {
                    c.object()
                        .is_some_and(|o| t.g.obj(o).chars.name == "Belligerent Regisaur")
                })
        }
        _ => false,
    })
}

#[test]
fn prismatic_ending_under_thorn_of_amethyst_needs_two_colors_not_x() {
    cr!("601.2f", "601.2h", "107.3a");
    rulesguru!(6636);
    let mut t = game(&["Thorn of Amethyst", "Prismatic Ending"]);
    let thorn = t.battlefield(P1, "Thorn of Amethyst");
    let ending = t.hand(P0, "Prismatic Ending");
    add_mana(&mut t, P0, "W");
    assert!(t.cast(P0, ending).x(0).target(thorn).try_go().is_err());
    // {W}, and another color for the {1} the Thorn adds.
    add_mana(&mut t, P0, "U");
    t.cast(P0, ending).x(0).target(thorn).go();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve_all();
    assert!(t.in_exile("Thorn of Amethyst"));
}

#[test]
fn a_spell_cast_for_free_still_has_its_additional_cost() {
    cr!("118.8d", "118.9d", "601.2f");
    ruling!("Magus of the Mind", "those must be paid to cast the card");
    rulesguru!(6661);
    for with_creature in [false, true] {
        let mut t = game(&["Endemic Plague", "Magus of the Mind"]);
        let magus = t.battlefield(P0, "Magus of the Mind");
        let elk = with_creature.then(|| t.battlefield(P0, "Grizzly Bears"));
        let lib = t.g.players[P0.idx()].library.clone();
        t.g.players[P0.idx()].library.clear();
        let plague = t.library_top(P0, "Endemic Plague");
        assert!(!lib.contains(&plague));
        add_mana(&mut t, P0, "U");
        t.activate(P0, magus, 0, &[]).unwrap();
        t.resolve_all();
        assert!(t.in_exile("Endemic Plague"));
        let plague = t.g.current(plague);
        let cast = t.cast(P0, plague).method(CastMethod::Free).try_go();
        assert_eq!(cast.is_ok(), with_creature);
        if let Some(elk) = elk {
            assert!(!t.on_battlefield(elk));
        }
    }
}

#[test]
fn beast_whisperer_sacrificed_to_natural_order_sees_no_creature_spell() {
    cr!("601.2h", "601.2i", "603.2");
    rulesguru!(6729);
    let mut t = game(&["Beast Whisperer", "Natural Order"]);
    let whisperer = t.battlefield(P0, "Beast Whisperer");
    stack_library(&mut t, P0, &["Grizzly Bears", "Swamp"]);
    let bears = t.g.library_top(P0).unwrap();
    let hand = t.hand_size(P0);
    let order = t.hand(P0, "Natural Order");
    t.answer_choose(P0, &[obj(whisperer)]);
    cast_for(&mut t, P0, order, "GGCC", &[]);
    t.answer_choose(P0, &[obj(bears)]);
    t.resolve_all();
    // Neither the sorcery nor the creature put onto the battlefield is a creature spell.
    assert!(t.on_battlefield(bears));
    assert_eq!(t.hand_size(P0), hand);
}

#[test]
fn an_elf_returned_for_wirewood_symbiotes_cost_is_gone_at_once() {
    cr!("602.2b", "601.2h", "117.3c");
    rulesguru!(6735);
    let mut t = game(&["Wirewood Symbiote", "Nath's Elite"]);
    let symbiote = t.battlefield(P0, "Wirewood Symbiote");
    let elite = t.battlefield(P0, "Nath's Elite");
    t.answer_choose(P0, &[obj(elite)]);
    t.activate(P0, symbiote, 0, &[obj(symbiote)]).unwrap();
    // The ability is on the stack and the Elite already in its owner's hand.
    assert_eq!(t.stack_len(), 1);
    assert!(t.in_hand(P0, "Nath's Elite"));
    let blade = t.hand(P1, "Doom Blade");
    add_mana(&mut t, P1, "BC");
    t.g.turn.priority = Some(P1);
    let from = t.asked().len();
    t.cast(P1, blade).try_go().unwrap();
    assert_eq!(targets_offered(&t, from), [obj(symbiote)]);
}

#[test]
fn trinisphere_after_affinity_for_artifacts() {
    cr!("601.2f", "702.41a");
    rulesguru!(6769);
    let mut t = game(&["Mistvault Bridge", "Trinisphere", "Utrom Monitor"]);
    t.battlefield(P0, "Mistvault Bridge");
    let trinisphere = t.battlefield(P0, "Trinisphere");
    // Five artifacts stand in for the Thopters.
    for _ in 0..5 {
        t.battlefield(P0, "Ornithopter");
    }
    let monitor = t.hand(P0, "Utrom Monitor");
    assert!(t.cast(P0, monitor).try_go().is_err());
    // Two more mana pay the {2}{U} it costs; a tapped Trinisphere leaves {U}.
    t.g.objects[trinisphere.0 as usize].tapped = true;
    t.g.dirty = true;
    t.g.recompute();
    t.cast(P0, monitor).go();
    t.resolve_all();
    assert!(t.on_battlefield(monitor));
}

#[test]
fn conspicuous_snoop_has_no_prospector_ability_while_the_prospector_is_cast() {
    cr!("401.5", "601.2a", "601.2g");
    ruling!(
        "Conspicuous Snoop",
        "While the top card isn't revealed, Conspicuous Snoop doesn't have any abilities"
    );
    interp!("unrevealed-top-card-grants-no-abilities");
    rulesguru!(6925);
    let mut t = game(&["Conspicuous Snoop", "Skirk Prospector"]);
    let snoop = t.battlefield(P0, "Conspicuous Snoop");
    let top = stack_library(
        &mut t,
        P0,
        &["Skirk Prospector", "Skirk Prospector", "Island"],
    );
    assert_eq!(ability_count_of(&mut t, snoop, "Sacrifice a Goblin"), 1);
    t.g.turn.priority = Some(P0);
    assert!(t.cast(P0, top[0]).try_go().is_err());
    assert!(t.on_battlefield(snoop));
    // Sacrificing the Snoop first makes the mana, but nothing lets the card be cast then.
    t.activate(P0, snoop, 0, &[])
        .or_else(|_| t.activate(P0, snoop, 1, &[]))
        .unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    assert!(t.cast(P0, top[0]).try_go().is_err());
    assert_eq!(t.zone(top[0]), Zone::Library(P0));
}

#[test]
fn an_insect_killed_before_grists_ability_resolves_cant_be_sacrificed() {
    cr!("603.12", "608.2c", "117.3b");
    rulesguru!(7257);
    let start = || {
        let mut t = game(&["Grist, the Hunger Tide", "Vertigo Spawn"]);
        let grist = t.battlefield(P0, "Grist, the Hunger Tide");
        let spawn = t.battlefield(P1, "Vertigo Spawn");
        let insect = t.battlefield(P0, "Grizzly Bears");
        activate_containing(&mut t, P0, grist, "sacrifice a creature").unwrap();
        (t, spawn, insect)
    };
    // In response to the ability: nothing is left to sacrifice, so nothing triggers.
    let (mut t, spawn, insect) = start();
    respond(&mut t, P1, "Lightning Bolt", "R", &[obj(insect)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.on_battlefield(spawn));
    // Once it resolves the creature has been sacrificed: only the trigger is left.
    let (mut t, spawn, insect) = start();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(insect)]);
    t.answer_targets(P0, &[obj(spawn)]);
    t.resolve();
    t.settle();
    assert!(!t.on_battlefield(insect));
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert!(!t.on_battlefield(spawn));
}

#[test]
fn a_token_copy_of_akim_sees_its_own_creation() {
    cr!("603.2", "603.10", "704.5j", "707.2");
    rulesguru!(7281);
    let mut t = game(&["Heat Shimmer", "Akim, the Soaring Wind"]);
    let akim = t.battlefield(P0, "Akim, the Soaring Wind");
    let shimmer = t.hand(P0, "Heat Shimmer");
    cast_for(&mut t, P0, shimmer, "RCC", &[obj(akim)]);
    t.resolve();
    t.settle();
    // The legend rule keeps one of them, and each has triggered.
    assert_eq!(t.named_on_battlefield("Akim, the Soaring Wind").len(), 1);
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    let birds = token_names(&t, P0)
        .iter()
        .filter(|n| n.contains("Bird"))
        .count();
    assert_eq!(birds, 2);
}

#[test]
fn archon_of_cruelty_against_a_player_hexproof_from_black() {
    cr!("702.11d", "603.3d", "115.4");
    rulesguru!(7282);
    let mut t = game(&["Archon of Cruelty", "Veil of Summer"]);
    t.battlefield(P1, "Grizzly Bears");
    let archon = t.hand(P0, "Archon of Cruelty");
    cast_for(&mut t, P0, archon, "BBCCCCCC", &[]);
    respond(&mut t, P1, "Veil of Summer", "G", &[]);
    let (mine, theirs) = (t.hand_size(P0), t.hand_size(P1));
    t.resolve();
    t.settle();
    assert!(t.on_battlefield(archon));
    assert_eq!(waiting(&t), 0);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (mine, theirs));
}

#[test]
fn teferis_permission_lets_a_sorcery_be_suspended_in_an_opponents_upkeep() {
    cr!("702.62a", "116.2f", "601.3b");
    rulesguru!(7369);
    for permitted in [false, true] {
        let mut t = game(&["Teferi, Time Raveler", "Heroes Remembered"]);
        let teferi = t.battlefield(P0, "Teferi, Time Raveler");
        let heroes = t.hand(P0, "Heroes Remembered");
        if permitted {
            activate_containing(&mut t, P0, teferi, "sorcery spells").unwrap();
            t.resolve_all();
        }
        t.advance_to(P1, Step::Upkeep);
        add_mana(&mut t, P0, "W");
        t.g.turn.priority = Some(P0);
        let can =
            t.g.legal_actions(P0)
                .iter()
                .any(|a| format!("{a:?}").contains("Suspend"));
        assert_eq!(can, permitted);
        assert_eq!(t.zone(heroes), Zone::Hand(P0));
    }
}

#[test]
fn gitrog_draws_once_forbidden_ritual_has_resolved() {
    cr!("603.3", "608.2c", "603.2c");
    rulesguru!(7755);
    let mut t = game(&["The Gitrog Monster", "Forbidden Ritual"]);
    t.battlefield(P1, "The Gitrog Monster");
    let lands = t.lands(P1, "Forest", 3);
    t.lands(P0, "Swamp", 3);
    let ritual = t.hand(P0, "Forbidden Ritual");
    cast_for(&mut t, P0, ritual, "BBCC", &[Entity::Player(P1)]);
    let hand = t.hand_size(P1);
    // Three times in all: once, and twice more.
    for (i, land) in lands.iter().enumerate() {
        t.answer(P1, DecisionKind::Option, Answer::Index(0));
        t.answer_choose(P1, &[obj(*land)]);
        t.answer_yes(P1, true);
        t.answer_yes(P0, i < 2);
    }
    t.resolve();
    t.settle();
    assert_eq!(t.life(P1), 20);
    assert_eq!(count_in(&t, Zone::Graveyard(P1), "Forest"), 3);
    // Nothing has been drawn yet: three abilities wait on the stack.
    assert_eq!(t.hand_size(P1), hand);
    assert_eq!(waiting(&t), 3);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand + 3);
}

#[test]
fn sepulchral_primordial_cant_be_the_target_of_its_own_trigger() {
    cr!("603.3d", "117.5", "115.1d");
    rulesguru!(7766);
    let mut t = game(&["Altar of Dementia", "Fated Return", "Sepulchral Primordial"]);
    let altar = t.battlefield(P0, "Altar of Dementia");
    let primordial = t.graveyard(P1, "Sepulchral Primordial");
    let bears = t.graveyard(P1, "Grizzly Bears");
    let fated = t.hand(P0, "Fated Return");
    cast_for(&mut t, P0, fated, "BBBCCCC", &[obj(primordial)]);
    let from = t.asked().len();
    t.resolve();
    t.settle();
    // The trigger's targets are chosen before anyone can use the Altar.
    let on_field = t.g.current(primordial);
    assert_eq!(t.zone(on_field), Zone::Battlefield);
    assert_eq!(waiting(&t), 1);
    assert_eq!(targets_offered(&t, from), [obj(t.g.current(bears))]);
    t.answer_choose(P0, &[obj(on_field)]);
    t.activate(P0, altar, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Sepulchral Primordial"));
}
