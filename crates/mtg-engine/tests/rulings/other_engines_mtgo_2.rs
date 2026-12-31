//! Situations Magic Online's patch notes name as fixed (docs/other-engines/index.tsv, source
//! `mtgo`): the notes of mid-2023 to 2024.

use crate::r_p015_common::energy;
use crate::r_p022_common::choose_color;
use crate::r_p081_common::{can_target_with, phased_out, player_counters, tapped};
use crate::r_p108_common::{obj, put_counters};
use crate::r_p144_common::on_top;
use crate::r_s01_common::{
    asked_since, attack_with, block_and_finish, creatures, custom_card, stack_library, supported,
    tapped_lands, tokens, with_subtype,
};
use crate::r_s02_common::{can_cast, create_token, destroy, target_candidates};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, give_control, has_kw};
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::{cast_new, lands_for_cost};
use mtg_engine::decision::Action;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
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
    game_of(2)
}

fn game_of(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The abilities on the stack as `p` gets priority in their `step`.
fn stacked_at(t: &mut TestGame, p: PlayerId, step: Step) -> usize {
    t.advance_to(p, step);
    t.settle();
    t.stack_len()
}

/// What `p` was offered in entity choices since decision `from`.
fn offered(t: &TestGame, p: PlayerId, from: usize) -> Vec<Entity> {
    t.offered_since(from)
        .iter()
        .filter(|(q, _)| *q == p)
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn a_sacrifice_you_may_make_is_of_your_own_permanents() {
    cr!("701.21a", "608.2d");
    for (name, mine) in [
        ("Shire Shirriff", "Goblin"),
        ("Invasion of New Capenna", "Goblin"),
    ] {
        supported(name);
        let mut t = game();
        let my_token = create_token(&mut t, P0, mine);
        let theirs = create_token(&mut t, P1, "Goblin");
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(my_token)]);
        t.enter(P0, name);
        t.resolve_all();
        assert!(!offered(&t, P0, from).contains(&obj(theirs)), "{name}");
        assert!(!t.on_battlefield(my_token), "{name}");
        // The reflexive ability's only possible target.
        assert!(!t.on_battlefield(theirs), "{name}");
    }
}

#[test]
fn no_counters_removed_means_no_mana() {
    cr!("608.2c");
    supported("Coalition Relic");
    for counters in [0, 1] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::Upkeep);
        let relic = t.battlefield(P0, "Coalition Relic");
        put_counters(&mut t, relic, "charge", counters);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        t.resolve_all();
        assert_eq!(t.g.player(P0).mana_pool.total(), counters as usize);
    }
}

#[test]
fn goldberry_gone_in_response_has_no_counters_to_move() {
    cr!("122.5", "118.12");
    supported("Goldberry, River-Daughter");
    // "Move one or more counters from Goldberry onto another target permanent you control.
    // If you do, draw a card."
    for destroyed in [false, true] {
        let mut t = game();
        let goldberry = t.battlefield(P0, "Goldberry, River-Daughter");
        put_counters(&mut t, goldberry, "+1/+1", 1);
        let bear = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Island", 1);
        t.answer_targets(P0, &[obj(bear)]);
        activate_containing(&mut t, P0, goldberry, "Move one or more").unwrap();
        if destroyed {
            destroy(&mut t, goldberry);
        }
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.counters(bear, "+1/+1"), !destroyed as u32);
        assert_eq!(t.hand_size(P0), hand + !destroyed as usize);
    }
}

#[test]
fn saruman_copies_a_card_of_no_more_than_the_second_spells_mana_value() {
    cr!("115.1", "202.3", "603.12");
    supported("Saruman of Many Colors");
    let mut t = game();
    t.battlefield(P0, "Saruman of Many Colors");
    let [shock, leak] = ["Shock", "Mana Leak"].map(|c| t.graveyard(P1, c));
    let divination = t.graveyard(P1, "Divination");
    let bear = t.graveyard(P1, "Grizzly Bears");
    cast_new(&mut t, P0, "Shock", &[pl(P1)]);
    t.resolve_all();
    let from = t.asked().len();
    // The second spell, of mana value 2.
    cast_new(&mut t, P0, "Mind Stone", &[]);
    t.resolve();
    t.settle();
    let all = target_candidates(&t, P0, from).concat();
    assert!(all.contains(&obj(shock)) && all.contains(&obj(leak)));
    assert!(!all.contains(&obj(divination)) && !all.contains(&obj(bear)));
}

#[test]
fn each_of_two_leechcrafts_wants_a_counter() {
    cr!("614.5", "614.6", "616.1f", "502.3");
    supported("Bewitching Leechcraft");
    // "If this creature would untap during your untap step, remove a +1/+1 counter from it
    // instead. If you do, untap it." Untapping it because of one effect is still untapping
    // during the untap step, which the other effect replaces.
    for (counters, untaps, left) in [(0, false, 0), (1, false, 0), (2, true, 0), (3, true, 1)] {
        let mut t = TestGame::new(2);
        let bear = t.battlefield(P1, "Grizzly Bears");
        put_counters(&mut t, bear, "+1/+1", counters);
        attach_new(&mut t, P0, "Bewitching Leechcraft", bear);
        attach_new(&mut t, P0, "Bewitching Leechcraft", bear);
        t.g.objects[bear.0 as usize].tapped = true;
        t.set_step(P0, Step::End);
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(tapped(&t, bear), !untaps, "{counters} counters");
        assert_eq!(t.counters(bear, "+1/+1"), left, "{counters} counters");
    }
    // One on each of two creatures: only the one with a counter untaps.
    let mut t = TestGame::new(2);
    let bears = [0, 1].map(|n| {
        let bear = t.battlefield(P1, "Grizzly Bears");
        put_counters(&mut t, bear, "+1/+1", n);
        attach_new(&mut t, P0, "Bewitching Leechcraft", bear);
        t.g.objects[bear.0 as usize].tapped = true;
        bear
    });
    t.set_step(P0, Step::End);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(bears.map(|b| tapped(&t, b)), [true, false]);
    assert_eq!(bears.map(|b| t.counters(b, "+1/+1")), [0, 0]);
}

#[test]
fn the_leechcraft_or_a_stun_counter_applies_first_as_the_creatures_controller_chooses() {
    cr!("616.1", "122.1d");
    // Either way the Bears stay tapped and lose the stun counter: "If a permanent with a stun
    // counter on it would become untapped, instead remove a stun counter from it." If the
    // Leechcraft's effect applies first, they lose the +1/+1 counter as well.
    for (first, left) in [(0, 0), (1, 1)] {
        let mut t = TestGame::new(2);
        let bear = t.battlefield(P1, "Grizzly Bears");
        put_counters(&mut t, bear, "+1/+1", 1);
        put_counters(&mut t, bear, "stun", 1);
        attach_new(&mut t, P0, "Bewitching Leechcraft", bear);
        t.g.objects[bear.0 as usize].tapped = true;
        t.set_step(P0, Step::End);
        t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
        t.advance_to(P1, Step::Upkeep);
        assert!(tapped(&t, bear));
        assert_eq!(t.counters(bear, "stun"), 0);
        assert_eq!(t.counters(bear, "+1/+1"), left, "{first}");
    }
}

#[test]
fn trinispheres_minimum_can_be_paid_with_convoke_and_delve() {
    cr!("601.2f", "702.51b", "702.66b", "702.126b", "118.7");
    supported("Trinisphere");
    // Gather Courage ({G}, convoke) costs {2}{G}: three creatures, one of them green.
    let mut t = game();
    t.battlefield(P0, "Trinisphere");
    let bears: Vec<_> = (0..3).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
    let card = t.hand(P0, "Gather Courage");
    let all: Vec<_> = bears.iter().map(|b| obj(*b)).collect();
    t.answer_choose(P0, &all);
    t.cast(P0, card).target(bears[0]).go();
    assert!(bears.iter().all(|b| tapped(&t, *b)));
    t.resolve_all();
    assert_eq!(t.pt(bears[0]), (4, 4));
    // Logic Knot ({X}{U}{U}, delve) with X = 0 costs {1}{U}{U}: the {1} by delve.
    let mut t = game();
    t.battlefield(P1, "Trinisphere");
    t.set_step(P1, Step::PrecombatMain);
    let spell = cast_new(&mut t, P1, "Craw Wurm", &[]);
    t.lands(P0, "Island", 2);
    let fodder = t.graveyard(P0, "Forest");
    let knot = t.hand(P0, "Logic Knot");
    t.answer_choose(P0, &[obj(fodder)]);
    t.cast(P0, knot).x(0).target(spell).go();
    assert_eq!(t.zone(fodder), Zone::Exile);
    // Two Islands more and nothing in the graveyard: it can't be cast, and with a card there
    // it can.
    let knot = t.hand(P0, "Logic Knot");
    t.lands(P0, "Island", 2);
    assert!(!can_cast(&mut t, P0, knot, CastMethod::Normal));
    t.graveyard(P0, "Forest");
    assert!(can_cast(&mut t, P0, knot, CastMethod::Normal));
    // With X = 0 Return to the Ranks ({X}{W}{W}, convoke) costs {1}{W}{W} and Battle at the
    // Bridge ({X}{B}, improvise) {2}{B}.
    for (name, land, helper, n) in [
        ("Return to the Ranks", "Plains", "Grizzly Bears", 1),
        ("Battle at the Bridge", "Swamp", "Bonesplitter", 2),
    ] {
        supported(name);
        let mut t = game();
        t.battlefield(P1, "Trinisphere");
        let giant = t.battlefield(P1, "Hill Giant");
        t.lands(P0, land, 3 - n);
        let card = t.hand(P0, name);
        assert!(!can_cast(&mut t, P0, card, CastMethod::Normal), "{name}");
        let helpers: Vec<_> = (0..n).map(|_| t.battlefield(P0, helper)).collect();
        t.answer_choose(P0, &helpers.iter().map(|h| obj(*h)).collect::<Vec<_>>());
        let cast = t.cast(P0, card).x(0);
        if name == "Battle at the Bridge" {
            cast.target(giant).go();
        } else {
            cast.go();
        }
        assert!(helpers.iter().all(|h| tapped(&t, *h)), "{name}");
    }
}

#[test]
fn merry_has_first_strike_only_while_equipped() {
    cr!("611.3a", "301.5a");
    supported("Merry, Esquire of Rohan");
    let mut t = game();
    let merry = t.battlefield(P0, "Merry, Esquire of Rohan");
    let bear = t.battlefield(P0, "Grizzly Bears");
    assert!(!has_kw(&t, merry, KeywordKind::FirstStrike));
    let sword = attach_new(&mut t, P0, "Bonesplitter", merry);
    assert!(has_kw(&t, merry, KeywordKind::FirstStrike));
    t.lands(P0, "Wastes", 1);
    t.answer_targets(P0, &[obj(bear)]);
    activate_containing(&mut t, P0, sword, "Equip").unwrap();
    t.resolve_all();
    assert_eq!(attached_to(&t, sword), Some(obj(bear)));
    assert!(!has_kw(&t, merry, KeywordKind::FirstStrike));
}

#[test]
fn creating_no_tokens_isnt_replaced() {
    cr!("614.1a", "614.7");
    supported("Peregrin Took");
    supported("Horn of Gondor");
    // "Create X 1/1 white Human Soldier creature tokens, where X is the number of Humans you
    // control": none, so no additional Food.
    for humans in [0, 1] {
        let mut t = game();
        t.battlefield(P0, "Peregrin Took");
        let horn = t.battlefield(P0, "Horn of Gondor");
        for _ in 0..humans {
            t.battlefield(P0, "Elite Vanguard");
        }
        t.lands(P0, "Wastes", 3);
        activate_containing(&mut t, P0, horn, "Create X").unwrap();
        t.resolve_all();
        assert_eq!(with_subtype(&t, P0, "Food").len(), humans);
        assert_eq!(tokens(&t, P0).len(), 2 * humans);
    }
}

#[test]
fn forth_eorlingas_makes_you_the_monarch_though_you_were_damaged_in_that_combat() {
    cr!("603.7a", "726.3");
    supported("Forth Eorlingas!");
    let mut t = game_of(3);
    mtg_engine::designations::become_monarch(&mut t.g, P2);
    t.lands(P0, "Plains", 3);
    t.lands(P0, "Mountain", 1);
    let card = t.hand(P0, "Forth Eorlingas!");
    t.cast(P0, card).x(2).go();
    t.resolve_all();
    let knights = with_subtype(&t, P0, "Knight");
    assert_eq!(knights.len(), 2);
    attack_with(&mut t, &[(knights[0], pl(P1)), (knights[1], pl(P1))]);
    // P1 damages P0 before the Knights deal their damage.
    cast_new(&mut t, P1, "Lightning Bolt", &[pl(P0)]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.g.monarch), (17, Some(P2)));
    block_and_finish(&mut t, P1, &[]);
    t.resolve_all();
    // The monarch, P2, wasn't dealt damage, so it isn't the monarch's own ability (CR 726.2)
    // that makes P0 the monarch.
    assert_eq!((t.life(P1), t.life(P2)), (16, 20));
    assert_eq!(t.g.monarch, Some(P0));
}

#[test]
fn hexproof_and_protection_given_to_a_player_stop_their_opponents() {
    cr!("702.11c", "702.16b", "702.16e", "702.16j");
    for name in [
        "Blossoming Calm",
        "Seht's Tiger",
        "The Stasis Coffin",
        "Teferi's Protection",
    ] {
        supported(name);
    }
    let bolt_can_target = |t: &mut TestGame, by: PlayerId, at: PlayerId| {
        crate::r_p081_common::can_target_with(t, by, "Lightning Bolt", pl(at))
    };
    let mut t = game();
    cast_new(&mut t, P0, "Blossoming Calm", &[]);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert!(!bolt_can_target(&mut t, P1, P0) && bolt_can_target(&mut t, P0, P0));
    // "Until your next turn".
    t.advance_to(P1, Step::End);
    assert!(!bolt_can_target(&mut t, P1, P0));
    t.advance_to(P0, Step::Upkeep);
    assert!(bolt_can_target(&mut t, P1, P0));
    // "Protection from the color of your choice until end of turn".
    let mut t = game();
    choose_color(&mut t, P0, Color::Red);
    t.enter(P0, "Seht's Tiger");
    t.resolve_all();
    assert!(!bolt_can_target(&mut t, P1, P0));
    assert!(
        can_target_with(&mut t, P1, "Mind Rot", pl(P0)),
        "from red only"
    );
    // Flame Rift: 4 damage to each player.
    cast_new(&mut t, P0, "Flame Rift", &[]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 16));
    cast_new(&mut t, P0, "Pestilence", &[]);
    t.resolve_all();
    let pestilence = t.named_on_battlefield("Pestilence")[0];
    t.lands(P0, "Swamp", 1);
    activate_containing(&mut t, P0, pestilence, "1 damage").unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (19, 15));
    t.advance_to(P1, Step::Upkeep);
    assert!(bolt_can_target(&mut t, P1, P0));
    // "Protection from everything until your next turn": from that player's own spells too.
    for name in ["The Stasis Coffin", "Teferi's Protection"] {
        let mut t = game();
        if name == "The Stasis Coffin" {
            let coffin = t.battlefield(P0, name);
            t.lands(P0, "Wastes", 2);
            activate_containing(&mut t, P0, coffin, "protection from everything").unwrap();
        } else {
            cast_new(&mut t, P0, name, &[]);
        }
        t.resolve_all();
        for (by, at, can) in [(P1, P0, false), (P0, P0, false), (P1, P1, true)] {
            assert_eq!(bolt_can_target(&mut t, by, at), can, "{name}: {by} at {at}");
        }
        t.advance_to(P1, Step::End);
        assert!(!bolt_can_target(&mut t, P1, P0), "{name}");
        // All damage is prevented: Glistener Elf (infect) gives no poison counter.
        let elf = t.battlefield(P1, "Glistener Elf");
        t.g.deal_damage(elf, pl(P0), 1, false);
        assert_eq!(player_counters(&t, P0, "poison"), 0, "{name}");
        t.advance_to(P0, Step::Upkeep);
        assert!(bolt_can_target(&mut t, P1, P0), "{name}");
        t.g.deal_damage(elf, pl(P0), 1, false);
        assert_eq!(player_counters(&t, P0, "poison"), 1, "{name}");
    }
}

#[test]
fn mowu_adds_a_counter_to_those_it_enters_with() {
    cr!("614.12", "122.6");
    supported("Mowu, Loyal Companion");
    for name in ["Otherworldly Journey", "Teferi's Time Twist"] {
        supported(name);
        let mut t = game();
        let mowu = t.battlefield(P0, "Mowu, Loyal Companion");
        cast_new(&mut t, P0, name, &[obj(mowu)]);
        t.resolve_all();
        assert_eq!(stacked_at(&mut t, P0, Step::End), 1, "{name}");
        t.resolve_all();
        assert_eq!(t.counters(mowu, "+1/+1"), 2, "{name}");
    }
    // Savage Summoning: "That creature enters with an additional +1/+1 counter on it."
    let mut t = game();
    cast_new(&mut t, P0, "Savage Summoning", &[]);
    t.resolve_all();
    let mowu = cast_new(&mut t, P0, "Mowu, Loyal Companion", &[]);
    t.resolve_all();
    assert_eq!(t.counters(mowu, "+1/+1"), 2);
}

#[test]
fn slivers_entering_trigger_every_ability_they_share_once() {
    cr!("702.141a", "603.6a", "603.3d");
    supported("Sliver Gravemother");
    supported("Harmonic Sliver");
    // Encore: a token copy for each opponent. Each of the two tokens gives both the ability
    // "When this permanent enters, destroy target artifact or enchantment": four abilities.
    let mut t = game_of(3);
    t.battlefield(P0, "Sliver Gravemother");
    let relics: Vec<_> = (0..4).map(|_| t.battlefield(P1, "Mind Stone")).collect();
    let card = t.graveyard(P0, "Harmonic Sliver");
    t.lands(P0, "Forest", 3);
    for r in &relics {
        t.answer_targets(P0, &[obj(*r)]);
    }
    activate_containing(&mut t, P0, card, "Encore").unwrap();
    t.resolve();
    t.settle();
    assert_eq!(tokens(&t, P0).len(), 2);
    assert_eq!(t.stack_len(), 4);
    t.resolve_all();
    assert!(relics.iter().all(|r| !t.on_battlefield(*r)));
    // A token from Sliver Hive has the ability once for one Harmonic Sliver.
    let mut t = game();
    let hive = t.battlefield(P0, "Sliver Hive");
    t.battlefield(P0, "Harmonic Sliver");
    let stone = t.battlefield(P1, "Mind Stone");
    t.lands(P0, "Wastes", 5);
    activate_containing(&mut t, P0, hive, "Create a").unwrap();
    t.answer_targets(P0, &[obj(stone)]);
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(!t.on_battlefield(stone));
}

#[test]
fn a_saga_returned_to_hand_still_returns_the_exiled_card() {
    cr!("113.7a", "607.2a", "715.2b");
    supported("The Princess Takes Flight");
    supported("Meticulous Excavation");
    let mut t = game();
    t.battlefield(P0, "Meticulous Excavation");
    let excavation = t.named_on_battlefield("Meticulous Excavation")[0];
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[obj(giant)]);
    let saga = t.enter(P0, "The Princess Takes Flight");
    t.resolve_all();
    assert_eq!(t.zone(giant), Zone::Exile);
    put_counters(&mut t, saga, "lore", 2);
    t.settle();
    t.lands(P0, "Plains", 3);
    t.answer_targets(P0, &[obj(saga)]);
    activate_containing(&mut t, P0, excavation, "Return target").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(saga), Zone::Hand(P0));
    assert!(t.on_battlefield(giant), "chapter III still resolves");
}

#[test]
fn a_land_thats_a_creature_still_taps_for_mana() {
    cr!("205.1b", "605.1a");
    supported("Spawning Pool");
    let mut t = game();
    let pool = t.battlefield(P0, "Spawning Pool");
    t.g.players[0]
        .mana_pool
        .add_type(mtg_engine::mana::ManaType::B, 2);
    activate_containing(&mut t, P0, pool, "becomes").unwrap();
    t.resolve_all();
    assert!(t.obj_now(pool).is(CardType::Creature) && t.obj_now(pool).is(CardType::Land));
    let before = t.g.player(P0).mana_pool.total();
    activate_containing(&mut t, P0, pool, "Add {B}").unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), before + 1);
}

#[test]
fn provisions_merchant_needs_a_food_sacrificed() {
    cr!("608.2d", "118.12");
    supported("Provisions Merchant");
    // "You may sacrifice a Food. If you do, attacking creatures get +1/+1 and gain trample
    // until end of turn." With no Food that can't be chosen.
    for (food, yes) in [(true, true), (true, false), (false, true)] {
        let mut t = game();
        let merchant = t.battlefield(P0, "Provisions Merchant");
        let bear = t.battlefield(P0, "Grizzly Bears");
        if food {
            create_token(&mut t, P0, "Food");
        }
        t.answer_yes(P0, yes);
        attack_with(&mut t, &[(merchant, pl(P1)), (bear, pl(P1))]);
        t.resolve_all();
        let sacrifice = food && yes;
        assert_eq!(t.pt(merchant), if sacrifice { (4, 4) } else { (3, 3) });
        assert_eq!(t.pt(bear), if sacrifice { (3, 3) } else { (2, 2) });
        assert_eq!(has_kw(&t, merchant, KeywordKind::Trample), sacrifice);
        assert_eq!(has_kw(&t, bear, KeywordKind::Trample), sacrifice);
        assert_eq!(with_subtype(&t, P0, "Food").len(), (food && !yes) as usize);
    }
}

#[test]
fn lord_skitters_blessing_needs_an_enchanted_creature() {
    cr!("603.4", "303.4b");
    supported("Lord Skitter's Blessing");
    for enchanted in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P0, "Lord Skitter's Blessing");
        let bear = t.battlefield(P0, "Grizzly Bears");
        if enchanted {
            attach_new(&mut t, P0, "Holy Strength", bear);
        }
        let hand = t.hand_size(P0);
        t.advance_to(P0, Step::Draw);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 1 + enchanted as usize);
        assert_eq!(t.life(P0), 20 - enchanted as i32);
    }
}

#[test]
fn a_player_can_concede_with_an_annihilator_trigger_on_the_stack() {
    cr!("104.3a", "800.4a", "702.86a");
    supported("Ulamog's Crusher");
    let mut t = game_of(3);
    let crusher = t.battlefield(P0, "Ulamog's Crusher");
    let theirs = t.lands(P1, "Forest", 3);
    let others = t.lands(P2, "Forest", 3);
    attack_with(&mut t, &[(crusher, pl(P1))]);
    assert_eq!(t.stack_len(), 1);
    t.answer(P1, DecisionKind::Priority, Answer::Action(Action::Concede));
    t.g.turn.priority = Some(P1);
    t.g.advance();
    t.settle();
    assert!(t.has_lost(P1));
    // Their lands leave the game with them: they aren't sacrificed, nor exiled.
    assert!(theirs.iter().all(|l| t.zone(*l) == Zone::Nowhere));
    t.resolve_all();
    assert_eq!(t.stack_len(), 0);
    assert!(t.on_battlefield(crusher));
    assert!(others.iter().all(|l| t.on_battlefield(*l)));
    t.advance_to(P2, Step::Upkeep);
    assert!(!t.has_lost(P0) && !t.has_lost(P2));
}

#[test]
fn flash_can_put_nothing_onto_the_battlefield() {
    cr!("608.2d");
    supported("Flash");
    let mut t = game();
    let bear = t.hand(P0, "Grizzly Bears");
    t.answer_yes(P0, false);
    t.answer_choose(P0, &[]);
    cast_new(&mut t, P0, "Flash", &[]);
    t.resolve_all();
    assert_eq!(t.zone(bear), Zone::Hand(P0));
}

#[test]
fn sacred_ground_ignores_lands_no_opponent_put_there() {
    cr!("603.2", "704.5j", "704.5g");
    supported("Sacred Ground");
    // The legend rule.
    let mut t = game();
    t.battlefield(P0, "Sacred Ground");
    let karakas = t.battlefield(P0, "Karakas");
    t.battlefield(P0, "Karakas");
    t.answer_choose(P0, &[obj(karakas)]);
    t.settle();
    // If it returned the card, the legend rule would put one into the graveyard again.
    assert_eq!(t.stack_len(), 0);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Karakas").len(), 1);
    assert_eq!(t.graveyard_size(P0), 1);
    // Lethal combat damage to a land creature, even from an opponent's creature.
    let mut t = game();
    t.battlefield(P0, "Sacred Ground");
    let arbor = t.battlefield(P0, "Dryad Arbor");
    let giant = t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::PrecombatMain);
    t.attack(&[(giant, pl(P0))], &[(arbor, giant)]);
    t.resolve_all();
    assert_eq!(t.zone(arbor), Zone::Graveyard(P0));
    // Its controller's own sacrifice, and an opponent's spell.
    let mut t = game();
    t.battlefield(P0, "Sacred Ground");
    let strip = t.battlefield(P0, "Strip Mine");
    let theirs = t.battlefield(P1, "Forest");
    t.answer_targets(P0, &[obj(theirs)]);
    activate_containing(&mut t, P0, strip, "Destroy target land").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(strip), Zone::Graveyard(P0));
    let forest = t.battlefield(P0, "Forest");
    t.set_step(P1, Step::PrecombatMain);
    cast_new(&mut t, P1, "Stone Rain", &[obj(forest)]);
    t.resolve_all();
    assert!(t.on_battlefield(forest));
}

#[test]
fn a_copy_of_a_spark_double_has_one_additional_counter() {
    cr!("707.2", "707.3", "707.9e");
    supported("Spark Double");
    let mut t = game();
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bear)]);
    let one = t.enter(P0, "Spark Double");
    assert_eq!(t.counters(one, "+1/+1"), 1);
    // Another Spark Double copying it, and a Clone.
    for name in ["Spark Double", "Clone"] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(one)]);
        let two = t.enter(P0, name);
        t.settle();
        assert_eq!(t.obj_now(two).chars.name, "Grizzly Bears");
        let expected = (name == "Spark Double") as u32;
        assert_eq!(t.counters(two, "+1/+1"), expected, "{name}");
    }
    // Copying one that copied nothing, it gains that one's ability: only the counter that
    // comes with the second copying is put on it.
    let mut t = game();
    t.battlefield(P0, "Glorious Anthem");
    let plain = t.battlefield(P0, "Spark Double");
    let bear = t.battlefield(P0, "Grizzly Bears");
    for copied in [plain, bear] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(copied)]);
    }
    let two = t.enter(P0, "Spark Double");
    t.settle();
    assert_eq!(t.obj_now(two).chars.name, "Grizzly Bears");
    assert_eq!(t.counters(two, "+1/+1"), 1);
}

#[test]
fn kutzil_draws_when_only_some_of_the_attackers_are_boosted() {
    cr!("603.2c", "208.4b");
    supported("Kutzil, Malamet Exemplar");
    let mut t = game();
    t.battlefield(P0, "Kutzil, Malamet Exemplar");
    let boosted = t.battlefield(P0, "Grizzly Bears");
    let plain = t.battlefield(P0, "Hill Giant");
    put_counters(&mut t, boosted, "+1/+1", 1);
    let hand = t.hand_size(P0);
    t.attack(&[(boosted, pl(P1)), (plain, pl(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 14);
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn an_opponent_cant_choose_a_draw_that_cant_happen() {
    cr!("608.2d", "121.3a");
    supported("Palantír of Orthanc");
    supported("Spirit of the Labyrinth");
    // P0 has drawn their card for the turn, and can draw no more.
    let mut t = game();
    t.battlefield(P0, "Palantír of Orthanc");
    t.battlefield(P1, "Spirit of the Labyrinth");
    t.g.draw_cards(P0, 1);
    on_top(&mut t, P0, &["Hill Giant", "Hill Giant", "Hill Giant"]);
    let hand = t.hand_size(P0);
    t.answer_yes(P1, true);
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!((t.graveyard_size(P0), t.life(P1)), (1, 16));
}

#[test]
fn a_star_plus_one_toughness_without_its_ability_is_one() {
    cr!("208.2a", "613.4a");
    ruling!(
        "Merfolk Trickster",
        "If its power and toughness are written as */*+1, it’s 0/1"
    );
    supported("Souls of the Lost");
    let mut t = game();
    let souls = t.battlefield(P1, "Souls of the Lost");
    t.graveyard(P1, "Forest");
    t.graveyard(P1, "Hill Giant");
    t.g.recompute();
    assert_eq!(t.pt(souls), (2, 3));
    t.answer_targets(P0, &[obj(souls)]);
    t.enter(P0, "Merfolk Trickster");
    t.resolve_all();
    assert_eq!(t.pt(souls), (0, 1));
    assert!(t.on_battlefield(souls) && tapped(&t, souls));
}

#[test]
fn exploring_with_an_empty_library_puts_the_counter() {
    cr!("701.44a");
    supported("Jadelight Ranger");
    let mut t = game();
    while let Some(c) = t.g.player(P0).library.last().copied() {
        t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
    }
    let ranger = t.enter(P0, "Jadelight Ranger");
    t.resolve_all();
    assert_eq!(t.counters(ranger, "+1/+1"), 2);
}

#[test]
fn intuition_finds_three_cards_if_there_are_three() {
    cr!("701.23d");
    supported("Intuition");
    // "Search your library for three cards": no quality is stated.
    let mut t = game();
    let from = t.asked().len();
    t.answer_choose(P0, &[]);
    cast_new(&mut t, P0, "Intuition", &[pl(P1)]);
    t.resolve_all();
    let min = t.asked()[from..].iter().find_map(|(p, d)| match d {
        Decision::ChooseEntities { min, max: 3, .. } if *p == P0 => Some(*min),
        _ => None,
    });
    assert_eq!(min, Some(3));
    assert_eq!(t.hand_size(P0), 1);
    // Two cards and Intuition itself.
    assert_eq!(t.graveyard_size(P0), 3);
}

#[test]
fn calculating_lich_costs_the_attacked_opponent_life() {
    cr!("508.3a", "802.2");
    supported("Calculating Lich");
    // "Whenever a creature attacks one of your opponents, that player loses 1 life."
    let mut t = game_of(3);
    t.battlefield(P0, "Calculating Lich");
    let one = t.battlefield(P1, "Grizzly Bears");
    let two = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(one, pl(P2)), (two, pl(P0))]);
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 20, 19));
}

#[test]
fn a_noncreature_card_manifested_is_a_creature_that_wasnt_cast() {
    cr!("701.40a", "614.12", "708.3");
    supported("Containment Priest");
    supported("Soul Summons");
    let mut t = game();
    t.battlefield(P1, "Containment Priest");
    let top = on_top(&mut t, P0, &["Forest"])[0];
    cast_new(&mut t, P0, "Soul Summons", &[]);
    t.resolve_all();
    assert_eq!(t.zone(top), Zone::Exile);
}

#[test]
fn a_countered_cast_trigger_costs_the_spell_no_abilities() {
    cr!("113.7", "110.1", "611.2c");
    supported("Tishana's Tidebinder");
    supported("Ulamog, the Ceaseless Hunger");
    // "If an ability of an artifact, creature, or planeswalker is countered this way, that
    // permanent loses all abilities": Ulamog is a spell, no permanent.
    let mut t = game();
    let lands = t.lands(P1, "Forest", 2);
    t.lands(P0, "Wastes", 10);
    let card = t.hand(P0, "Ulamog, the Ceaseless Hunger");
    t.answer_targets(P0, &[obj(lands[0]), obj(lands[1])]);
    let spell = t.cast(P0, card).go();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    let trigger = *t.g.stack.last().unwrap();
    t.answer_targets(P1, &[obj(trigger)]);
    t.enter(P1, "Tishana's Tidebinder");
    t.resolve_all();
    assert!(lands.iter().all(|l| t.on_battlefield(*l)));
    assert!(t.on_battlefield(spell));
    assert!(has_kw(&t, spell, KeywordKind::Indestructible));
    // "Whenever Ulamog attacks, defending player exiles the top twenty cards of their library."
    let ulamog = t.g.current(spell);
    t.g.objects[ulamog.0 as usize].summoning_sick = false;
    let library = t.library_size(P1);
    attack_with(&mut t, &[(ulamog, pl(P1))]);
    t.resolve_all();
    assert_eq!(t.library_size(P1), library - 20);
}

#[test]
fn soul_search_makes_a_spirit_only_for_a_cheap_card_it_exiled() {
    cr!("608.2c", "608.2h");
    interp!("comparison-with-a-missing-object-is-false");
    ruling!(
        "Soul Search",
        "If the exiled card doesn't have a mana cost, its mana value is 0."
    );
    supported("Soul Search");
    for (name, spirit) in [
        ("Shock", true),
        ("Ancestral Vision", true),
        ("Hill Giant", false),
        ("Forest", false),
    ] {
        let mut t = game();
        let card = t.hand(P1, name);
        t.answer_choose(P0, &[obj(card)]);
        cast_new(&mut t, P0, "Soul Search", &[pl(P1)]);
        t.resolve_all();
        assert_eq!(
            with_subtype(&t, P0, "Spirit").len(),
            spirit as usize,
            "{name}"
        );
        let exiled = t.zone(card) == Zone::Exile;
        assert_eq!(exiled, name != "Forest", "{name}");
    }
}

#[test]
fn a_card_not_found_has_no_mana_value_to_compare() {
    cr!("608.2c", "701.23b");
    interp!("comparison-with-a-missing-object-is-false");
    // Anchor to Reality: "If it has mana value less than the sacrificed permanent's mana
    // value, scry 2." An Equipment of mana value 1 for a sacrificed Mind Stone, or none.
    supported("Anchor to Reality");
    for found in [true, false] {
        let mut t = game();
        let equipment = stack_library(&mut t, P0, &["Bonesplitter", "Forest", "Island"])[0];
        t.battlefield(P0, "Mind Stone");
        let find: &[Entity] = if found { &[obj(equipment)] } else { &[] };
        cast_new(&mut t, P0, "Anchor to Reality", &[]);
        t.answer_choose(P0, find);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(t.on_battlefield(equipment), found);
        let scried = asked_since(&t, from)
            .iter()
            .any(|(_, d)| matches!(d, Decision::Scry { .. }));
        assert_eq!(scried, found);
    }
    // Transmute Artifact: "If that card's mana value is less than or equal to the sacrificed
    // artifact's mana value, put it onto the battlefield. If it's greater, you may pay {X}
    // ...": with no card found, neither, and nothing is asked.
    supported("Transmute Artifact");
    for found in [true, false] {
        let mut t = game();
        let stone = t.library_top(P0, "Mind Stone");
        let thopter = t.battlefield(P0, "Ornithopter");
        t.lands(P0, "Island", 2);
        let find: &[Entity] = if found { &[obj(stone)] } else { &[] };
        cast_new(&mut t, P0, "Transmute Artifact", &[]);
        t.answer_choose(P0, &[obj(thopter)]);
        t.answer_choose(P0, find);
        t.answer_yes(P0, true);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(t.zone(thopter), Zone::Graveyard(P0));
        assert_eq!(t.on_battlefield(stone), found);
        let paid = asked_since(&t, from)
            .iter()
            .any(|(_, d)| matches!(d, Decision::YesNo { .. }));
        assert_eq!(paid, found);
        assert_eq!(tapped_lands(&t, P0), 2 + 2 * found as usize);
    }
}

#[test]
fn a_stolen_homicide_investigator_investigates_for_its_new_controller() {
    cr!("109.5", "603.2", "701.16a");
    supported("Homicide Investigator");
    let mut t = game();
    let investigator = t.battlefield(P0, "Homicide Investigator");
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    give_control(&mut t, investigator, P1);
    destroy(&mut t, mine);
    assert_eq!(t.stack_len(), 0);
    destroy(&mut t, theirs);
    t.resolve_all();
    assert_eq!(with_subtype(&t, P1, "Clue").len(), 1);
    assert_eq!(with_subtype(&t, P0, "Clue").len(), 0);
}

#[test]
fn a_copy_of_a_split_card_can_be_cast_as_either_half() {
    cr!("709.3", "709.3c", "707.12");
    supported("Reenact the Crime");
    // Fire // Ice.
    for (half, damage) in [(0, 2), (1, 0)] {
        let mut t = game();
        t.lands(P0, "Island", 4);
        let victim = t.battlefield(P1, "Grizzly Bears");
        let library = t.library_size(P0);
        let ice = t.hand(P1, "Fire // Ice");
        t.g.discard(P1, ice, None);
        t.settle();
        let ice = t.g.current(ice);
        let card = t.hand(P0, "Reenact the Crime");
        t.cast(P0, card).target(ice).go();
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(half));
        if half == 0 {
            t.answer_targets(P0, &[pl(P1)]);
        } else {
            t.answer_targets(P0, &[obj(victim)]);
        }
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - damage, "half {half}");
        assert_eq!(tapped(&t, victim), half == 1);
        assert_eq!(t.library_size(P0), library - half);
        assert_eq!(t.zone(ice), Zone::Exile);
    }
}

#[test]
fn skyfisher_spider_exiled_in_response_still_gains_life() {
    cr!("113.7a", "115.2", "400.7e", "608.2c", "608.2h");
    supported("Skyfisher Spider");
    let mut t = game();
    let spider = t.battlefield(P0, "Skyfisher Spider");
    t.graveyard(P0, "Hill Giant");
    destroy(&mut t, spider);
    assert_eq!(t.stack_len(), 1);
    let ooze = t.battlefield(P1, "Scavenging Ooze");
    t.lands(P1, "Forest", 1);
    let card = t.g.current(spider);
    t.answer_targets(P1, &[obj(card)]);
    activate_containing(&mut t, P1, ooze, "Exile target").unwrap();
    t.resolve();
    assert_eq!(t.zone(spider), Zone::Exile);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    // Without a response the Spider is counted too, and exiled after that.
    let mut t = game();
    let spider = t.battlefield(P0, "Skyfisher Spider");
    t.graveyard(P0, "Hill Giant");
    destroy(&mut t, spider);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.zone(spider), Zone::Exile);
}

#[test]
fn a_tapped_gold_can_be_sacrificed_for_mana() {
    cr!("111.10c", "605.3a");
    let mut t = game();
    let gold = create_token(&mut t, P0, "Gold");
    t.g.objects[gold.0 as usize].tapped = true;
    activate_containing(&mut t, P0, gold, "Sacrifice this").unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    assert!(!t.on_battlefield(gold));
}

#[test]
fn calamity_copies_no_creature_that_left_the_battlefield() {
    cr!("109.2", "702.171c");
    interp!("creature-that-saddled-it-is-chosen-on-the-battlefield");
    supported("Calamity, Galloping Inferno");
    for gone in [false, true] {
        let mut t = game();
        let calamity = t.battlefield(P0, "Calamity, Galloping Inferno");
        let giant = t.battlefield(P0, "Hill Giant");
        t.answer_choose(P0, &[obj(giant)]);
        activate_containing(&mut t, P0, calamity, "Saddle").unwrap();
        t.resolve_all();
        attack_with(&mut t, &[(calamity, pl(P1))]);
        assert_eq!(t.stack_len(), 1);
        if gone {
            destroy(&mut t, giant);
        }
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), if gone { 0 } else { 2 });
    }
}

/// "... create a token that's a copy of one of them.": as Calamity.
#[test]
fn twilight_diviner_copies_no_creature_that_left_the_battlefield() {
    cr!("109.2", "603.2c");
    interp!("creature-that-saddled-it-is-chosen-on-the-battlefield");
    supported("Twilight Diviner");
    for gone in [false, true] {
        let mut t = game();
        t.battlefield(P0, "Twilight Diviner");
        let dead = t.graveyard(P0, "Hill Giant");
        lands_for_cost(&mut t, P0, "Reanimate");
        let reanimate = t.hand(P0, "Reanimate");
        t.cast(P0, reanimate).target(dead).go();
        t.resolve_top();
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if gone {
            let giant = t.named_on_battlefield("Hill Giant")[0];
            destroy(&mut t, giant);
        }
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), if gone { 0 } else { 1 });
    }
}

#[test]
fn deadly_cover_up_exiles_only_cards_with_the_exiled_cards_name() {
    cr!("701.23a", "614.6", "608.2c");
    supported("Deadly Cover-Up");
    let mut t = game();
    t.battlefield(P0, "Leyline of the Void");
    let giant = t.battlefield(P1, "Hill Giant");
    let other_giant = t.hand(P1, "Hill Giant");
    let shock = t.graveyard(P1, "Shock");
    let in_hand = t.hand(P1, "Shock");
    let in_library = t.library_top(P1, "Shock");
    t.graveyard(P0, "Craw Wurm");
    lands_for_cost(&mut t, P0, "Deadly Cover-Up");
    let card = t.hand(P0, "Deadly Cover-Up");
    let wurm = t.g.player(P0).graveyard[0];
    t.answer_choose_moved(P0, &[obj(wurm)]);
    t.cast(P0, card).kicked(true).go();
    t.answer_choose(P0, &[obj(shock)]);
    t.answer_choose(P0, &[obj(in_hand), obj(in_library)]);
    let hand = t.hand_size(P1);
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(t.zone(giant), Zone::Exile, "Leyline of the Void");
    for c in [shock, in_hand, in_library] {
        assert_eq!(t.zone(c), Zone::Exile);
    }
    assert_eq!(t.zone(other_giant), Zone::Hand(P1));
    // The search is for "any number of cards with that name": Shock, not Leyline's Hill Giant.
    let found = offered(&t, P0, from);
    assert!(found.contains(&obj(in_hand)) && found.contains(&obj(in_library)));
    assert!(!found.contains(&obj(other_giant)));
    // One card was exiled from the hand: one drawn.
    assert_eq!(t.hand_size(P1), hand);
    assert_eq!(crate::r_p163_common::shuffles(&t, P1), 1);
}

#[test]
fn furious_rise_lets_only_the_last_exiled_card_be_played() {
    cr!("611.2a");
    supported("Furious Rise");
    let mut t = game();
    t.battlefield(P0, "Furious Rise");
    t.battlefield(P0, "Craw Wurm");
    let first = on_top(&mut t, P0, &["Memnite"])[0];
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(first), Zone::Exile);
    t.advance_to(P1, Step::End);
    // P0 draws the Forest, and the Ornithopter is exiled.
    let second = on_top(&mut t, P0, &["Forest", "Ornithopter"])[1];
    t.advance_to(P0, Step::PrecombatMain);
    assert!(can_cast(&mut t, P0, first, CastMethod::Normal));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(second), Zone::Exile);
    on_top(&mut t, P0, &["Forest"]);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!can_cast(&mut t, P0, first, CastMethod::Normal));
    assert!(can_cast(&mut t, P0, second, CastMethod::Normal));
}

#[test]
fn narset_lets_only_noncreature_spells_be_cast() {
    cr!("305.1", "601.3");
    ruling!(
        "Narset, Enlightened Master",
        "You can't play any land cards exiled with Narset."
    );
    supported("Narset, Enlightened Master");
    let mut t = game();
    let narset = t.battlefield(P0, "Narset, Enlightened Master");
    let cards = on_top(&mut t, P0, &["Opt", "Forest", "Memnite", "Mind Stone"]);
    t.attack(&[(narset, pl(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let actions = t.g.legal_actions(P0);
    let playable = |c: ObjectId| {
        let c = t.g.current(c);
        actions.iter().any(|a| match a {
            Action::Cast { card, .. } | Action::PlayLand { card } => *card == c,
            _ => false,
        })
    };
    let can: Vec<bool> = cards.iter().map(|c| playable(*c)).collect();
    assert_eq!(can, [true, false, false, true]);
}

#[test]
fn your_own_vorinclex_and_aether_refinery_make_four_energy() {
    cr!("614.5", "616.1", "107.14");
    supported("Aether Refinery");
    let mut t = game();
    let refinery = t.battlefield(P0, "Aether Refinery");
    t.battlefield(P0, "Vorinclex, Monstrous Raider");
    t.answer(P0, DecisionKind::X, Answer::Number(0));
    activate_containing(&mut t, P0, refinery, "You get").unwrap();
    t.resolve_all();
    assert_eq!(energy(&t, P0), 4);
}

#[test]
fn urzas_incubator_reduces_only_creature_spells() {
    cr!("601.2f", "308.1");
    supported("Urza's Incubator");
    let mut t = game();
    choose_creature_type(&mut t, P0, "Goblin");
    t.enter(P0, "Urza's Incubator");
    let piker = t.hand(P0, "Goblin Piker");
    // Goblin Piker, {1}{R}, for {R}: the reduction covers generic mana only.
    t.lands(P0, "Mountain", 1);
    assert!(can_cast(&mut t, P0, piker, CastMethod::Normal));
    // A kindred Goblin instant with generic mana in its cost gets nothing off.
    let grenade = custom_card(
        "Test Grenade",
        "Kindred Instant — Goblin",
        "{2}{R}",
        None,
        "Test Grenade deals 2 damage to any target.",
    );
    let grenade = t.custom(P0, grenade, Zone::Hand(P0));
    assert!(!can_cast(&mut t, P0, grenade, CastMethod::Normal));
    t.lands(P0, "Mountain", 2);
    assert!(can_cast(&mut t, P0, grenade, CastMethod::Normal));
}

#[test]
fn a_cast_trigger_cant_target_a_creature_with_hexproof_from_abilities() {
    cr!("702.11d", "113.3c");
    ruling!(
        "Volatile Stormdrake",
        "Volatile Stormdrake can't be the target of any activated or triggered abilities your opponents control."
    );
    supported("Depth Defiler");
    let mut t = game();
    let drake = t.battlefield(P1, "Volatile Stormdrake");
    let bear = t.battlefield(P1, "Grizzly Bears");
    let mine = t.battlefield(P0, "Volatile Stormdrake");
    let from = t.asked().len();
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.lands(P0, "Island", 5);
    let card = t.hand(P0, "Depth Defiler");
    t.cast(P0, card).go();
    t.settle();
    let all = target_candidates(&t, P0, from).concat();
    assert!(all.contains(&obj(bear)) && all.contains(&obj(mine)));
    assert!(!all.contains(&obj(drake)));
}

#[test]
fn a_bestowed_aura_phases_in_as_an_aura() {
    cr!("702.26g", "702.26i", "702.103g");
    supported("Boon Satyr");
    let mut t = game();
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 5);
    let satyr = t.hand(P0, "Boon Satyr");
    t.cast(P0, satyr)
        .method(CastMethod::Keyword(KeywordKind::Bestow))
        .target(bear)
        .go();
    t.resolve_all();
    assert_eq!(t.pt(bear), (6, 4));
    let satyr = t.g.current(satyr);
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![bear]);
    t.settle();
    assert!(phased_out(&t, bear) && phased_out(&t, satyr));
    t.advance_to(P0, Step::Upkeep);
    assert!(!phased_out(&t, bear) && !phased_out(&t, satyr));
    assert_eq!(attached_to(&t, satyr), Some(obj(bear)));
    assert!(!t.obj_now(satyr).is(CardType::Creature));
    assert!(t.obj_now(satyr).chars.has_subtype("Aura"));
    assert_eq!(t.pt(bear), (6, 4));
    // Phased out by itself, it phases in attached to the creature, still an Aura.
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![satyr]);
    t.settle();
    assert!(!phased_out(&t, bear) && phased_out(&t, satyr));
    assert_eq!(t.pt(bear), (2, 2));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(!phased_out(&t, satyr));
    assert_eq!(attached_to(&t, satyr), Some(obj(bear)));
    assert!(!t.obj_now(satyr).is(CardType::Creature));
    assert_eq!(t.pt(bear), (6, 4));
    // Phased out by itself, it phases in unattached if the creature has left: a creature.
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![satyr]);
    t.settle();
    assert!(!phased_out(&t, bear) && phased_out(&t, satyr));
    destroy(&mut t, bear);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(!phased_out(&t, satyr));
    assert_eq!(attached_to(&t, satyr), None);
    assert!(t.obj_now(satyr).is(CardType::Creature));
    assert_eq!(t.pt(satyr), (4, 2));
}

#[test]
fn every_land_is_a_desert_with_dune_chanter() {
    cr!("106.3", "205.1b");
    supported("Cataclysmic Prospecting");
    supported("Dune Chanter");
    let mut t = game();
    t.battlefield(P0, "Dune Chanter");
    let lands = t.lands(P0, "Mountain", 3);
    let card = t.hand(P0, "Cataclysmic Prospecting");
    t.cast(P0, card).x(1).go();
    t.resolve_all();
    let treasures = with_subtype(&t, P0, "Treasure");
    assert_eq!(treasures.len(), 3);
    assert!(treasures.iter().all(|c| tapped(&t, *c)));
    // "In addition to their other types."
    for land in lands {
        assert!(["Mountain", "Desert"].map(|s| t.obj_now(land).chars.has_subtype(s)) == [true; 2]);
    }
}

#[test]
fn reanimate_costs_life_though_the_creature_cant_enter() {
    cr!("614.17d", "608.2c", "101.3");
    supported("Reanimate");
    let mut t = game();
    t.battlefield(P1, "Grafdigger's Cage");
    let bear = t.graveyard(P1, "Grizzly Bears");
    cast_new(&mut t, P0, "Reanimate", &[obj(bear)]);
    t.resolve_all();
    assert_eq!(t.zone(bear), Zone::Graveyard(P1));
    assert_eq!(t.life(P0), 18);
}

#[test]
fn a_manifested_card_asks_nothing_as_it_enters() {
    cr!("708.2", "708.3", "701.40a");
    supported("Soul Summons");
    // "As this creature enters, choose a creature type", "... a color", "... a number".
    for name in [
        "Metallic Mimic",
        "Voice of All",
        "Iona, Shield of Emeria",
        "Sanctum Prelate",
    ] {
        supported(name);
        // Face up, it asks.
        let mut t = game();
        let from = t.asked().len();
        t.enter(P0, name);
        assert!(t.asked().len() > from, "{name}");
        let mut t = game();
        let top = on_top(&mut t, P0, &[name])[0];
        cast_new(&mut t, P0, "Soul Summons", &[]);
        let from = t.asked().len();
        t.resolve_all();
        assert!(t.on_battlefield(top));
        assert_eq!(t.pt(top), (2, 2));
        let choices = (t.offered_since(from))
            .iter()
            .filter(|(_, d)| !matches!(d, Decision::Priority { .. }))
            .count();
        assert_eq!(choices, 0, "{name}");
    }
}

#[test]
fn a_land_creature_nadu_reveals_is_exiled_by_containment_priest() {
    cr!("614.1a", "614.12", "205.2b");
    supported("Nadu, Winged Wisdom");
    let mut t = game();
    t.battlefield(P1, "Containment Priest");
    t.battlefield(P0, "Nadu, Winged Wisdom");
    let bear = t.battlefield(P0, "Grizzly Bears");
    for (name, zone) in [("Dryad Arbor", Zone::Exile), ("Forest", Zone::Battlefield)] {
        let top = on_top(&mut t, P0, &[name])[0];
        cast_new(&mut t, P0, "Giant Growth", &[obj(bear)]);
        t.resolve_all();
        assert_eq!(t.zone(top), zone, "{name}");
    }
}

#[test]
fn compleated_and_a_counter_doubler_apply_in_either_order() {
    cr!("702.150a", "616.1", "616.1f");
    ruling!(
        "Vraska, Betrayal's Sting",
        "Other replacement effects that would change the number of loyalty counters Vraska enters with will apply as normal."
    );
    supported("Vraska, Betrayal's Sting");
    // Six loyalty, 2 life paid: doubled first, 6 x 2 - 2 = 10; compleated first,
    // (6 - 2) x 2 = 8. Vraska's controller chooses. Innkeeper's Talent at level 3 doubles the
    // counters its controller puts, those a permanent of theirs enters with included.
    for doubler in ["Doubling Season", "Innkeeper's Talent"] {
        supported(doubler);
        let mut results = vec![];
        for order in 0..2 {
            let mut t = game();
            let d = t.battlefield(P0, doubler);
            if doubler == "Innkeeper's Talent" {
                mtg_engine::classes::set_level(&mut t.g, d, 3);
            }
            t.lands(P0, "Swamp", 5);
            let card = t.hand(P0, "Vraska, Betrayal's Sting");
            t.answer(P0, DecisionKind::Replacement, Answer::Index(order));
            t.cast(P0, card).go();
            t.resolve_all();
            assert_eq!(t.life(P0), 18);
            results.push(t.counters(card, "loyalty"));
        }
        results.sort();
        assert_eq!(results, [8, 10], "{doubler}");
    }
}

#[test]
fn quicken_lets_a_sorcery_card_be_suspended_at_instant_speed() {
    cr!("702.62a", "116.2f", "702.8a");
    ruling!(
        "Quicken",
        "you can Suspend a sorcery in your hand any time you can cast an instant. As soon as you actually cast a sorcery, you lose this capability."
    );
    supported("Quicken");
    supported("Rift Bolt");
    let mut t = game();
    t.set_step(P1, Step::PrecombatMain);
    let bolt = t.hand(P0, "Rift Bolt");
    t.lands(P0, "Mountain", 1);
    let suspends = |t: &mut TestGame, bolt: ObjectId| {
        t.g.turn.priority = Some(P0);
        t.g.recompute();
        t.g.legal_actions(P0).iter().find_map(|a| match a {
            Action::Special(s) if s.object() == Some(bolt) => Some(a.clone()),
            _ => None,
        })
    };
    assert!(suspends(&mut t, bolt).is_none());
    cast_new(&mut t, P0, "Quicken", &[]);
    t.resolve_all();
    let action = suspends(&mut t, bolt).expect("Rift Bolt can be suspended");
    t.g.perform_action(P0, action).unwrap();
    assert_eq!(t.zone(bolt), Zone::Exile);
    assert_eq!(t.counters(bolt, "time"), 1);
    // That wasn't casting it: another can be suspended, until a sorcery is cast.
    let another = t.hand(P0, "Rift Bolt");
    t.lands(P0, "Mountain", 1);
    assert!(suspends(&mut t, another).is_some());
    cast_new(&mut t, P0, "Divination", &[]);
    t.lands(P0, "Mountain", 1);
    assert!(suspends(&mut t, another).is_none());
}

#[test]
fn a_spliced_spell_is_reduced_then_raised_to_trinispheres_minimum() {
    cr!("601.2f", "702.47a");
    supported("Ruby Medallion");
    supported("Trinisphere");
    // Lava Spike {R} with Desperate Ritual ({1}{R}) spliced once: {1}{R}{R}, reduced by {1} to
    // {R}{R}, raised to three mana. Without the splice: {R}, raised to three. Spliced twice:
    // {2}{R}{R}{R}, reduced to four mana, which is enough.
    for (rituals, cost) in [(0, 3), (1, 3), (2, 4)] {
        let mut t = game();
        t.battlefield(P0, "Trinisphere");
        t.battlefield(P0, "Ruby Medallion");
        t.lands(P0, "Mountain", 5);
        for _ in 0..rituals {
            t.hand(P0, "Desperate Ritual");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        }
        let spike = t.hand(P0, "Lava Spike");
        t.cast(P0, spike).target(P1).go();
        assert_eq!(tapped_lands(&t, P0), cost, "{rituals} spliced");
        t.resolve_all();
        assert_eq!(t.life(P1), 17);
        assert_eq!(t.g.player(P0).mana_pool.total(), 3 * rituals);
    }
}

#[test]
fn a_planeswalker_or_battle_dealt_too_much_damage_has_no_counters_left() {
    cr!("120.3c", "120.3h", "704.5i", "704.5v");
    let mut t = game();
    let huatli = t.battlefield(P1, "Huatli, Radiant Champion");
    let giant = t.battlefield(P0, "Craw Wurm");
    crate::r_s06_common::damage(&mut t, giant, 6, huatli);
    assert_eq!(t.zone(huatli), Zone::Graveyard(P1));
    let battle = t.enter(P0, "Invasion of Gobakhan");
    t.resolve_all();
    crate::r_s06_common::damage(&mut t, giant, 60, battle);
    assert_eq!(t.counters(battle, "defense"), 0);
    assert_eq!(creatures(&t, P0), vec![giant]);
    // The Siege stays while its ability is on the stack. With that ability countered, it's put
    // into the graveyard.
    assert!(t.on_battlefield(battle));
    assert_eq!(t.stack_len(), 1);
    let defeated = t.g.stack[0];
    cast_new(&mut t, P0, "Stifle", &[obj(defeated)]);
    t.resolve_all();
    assert_eq!(t.zone(battle), Zone::Graveyard(P0));
}
