//! CR 121.2a: an instruction to draw multiple cards is modified as a whole by an effect that
//! refers to the number of cards drawn, before any of its single draws. "For each [...], you
//! draw a card" is one such instruction, whatever is counted: Alms Collector's ruling
//! (2017-08-25) has you count the word "draw". Found by judge audit 3 (the engine drew once
//! for each player or object, so Alms Collector never applied). The same for damage dealt
//! "for each".

use crate::r603_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Alms Collector — "If an opponent would draw two or more cards, instead you and that player
/// each draw a card." How many cards each player draws from `play`, performed by P0 in a
/// three-player game, without and with P1's Alms Collector.
fn draws(play: impl Fn(&mut TestGame)) -> [[usize; 3]; 2] {
    [false, true].map(|alms| {
        let mut t = TestGame::new(3);
        if alms {
            t.battlefield(P1, "Alms Collector");
        }
        play(&mut t);
        [P0, P1, P2].map(|p| t.g.history.cards_drawn.get(&p).copied().unwrap_or(0) as usize)
    })
}

#[test]
fn a_card_drawn_for_each_of_several_players_is_one_instruction() {
    cr!("121.2", "121.2a");
    ruling!(
        "Alms Collector",
        "To determine whether a player is instructed to draw multiple once or instructed multiple times to draw one card, count how many times the word “draw” is used."
    );
    for c in [
        "Alms Collector",
        "Refurbished Familiar",
        "Hollow Marauder",
        "Garruk, Veiled Butcher",
    ] {
        supported(c);
    }
    // "When this creature enters, each opponent discards a card. For each opponent who can't,
    // you draw a card." Neither opponent has a card in hand.
    let familiar = |t: &mut TestGame| {
        let familiar = t.hand(P0, "Refurbished Familiar");
        t.lands(P0, "Swamp", 4);
        t.cast(P0, familiar).go();
        t.resolve_all();
    };
    assert_eq!(draws(familiar), [[2, 0, 0], [1, 1, 0]]);
    // With only one opponent who can't, it's an instruction to draw one card.
    let one = |t: &mut TestGame| {
        t.hand(P2, "Plains");
        familiar(t);
    };
    assert_eq!(draws(one), [[1, 0, 0], [1, 0, 0]]);
    // "When this creature enters, any number of target opponents each discard a card. For each
    // of those opponents who didn't discard a card with mana value 4 or greater, draw a card."
    let marauder = |t: &mut TestGame| {
        let marauder = t.hand(P0, "Hollow Marauder");
        t.lands(P0, "Swamp", 7);
        t.answer_targets(P0, &[Entity::Player(P1), Entity::Player(P2)]);
        t.cast(P0, marauder).go();
        t.resolve_all();
    };
    assert_eq!(draws(marauder), [[2, 0, 0], [1, 1, 0]]);
    // "Each opponent discards two cards. For each opponent who didn't discard two nonland
    // cards this way, you draw a card."
    let garruk = |t: &mut TestGame| {
        t.hand(P1, "Shock");
        let garruk = t.battlefield(P0, "Garruk, Veiled Butcher");
        t.set_step(P0, Step::PrecombatMain);
        t.activate(P0, garruk, 2, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(garruk, "loyalty"), 2);
    };
    assert_eq!(draws(garruk), [[2, 0, 0], [1, 1, 0]]);
}

#[test]
fn a_card_each_of_several_players_has_you_draw_is_one_instruction() {
    cr!("118.12a", "121.2", "121.2a");
    ruling!(
        "Decoy Gambit",
        "After all choices are made, you draw the appropriate number of cards."
    );
    ruling!(
        "Alms Collector",
        "count how many times the word “draw” is used."
    );
    supported("Decoy Gambit");
    // "For each opponent, choose up to one target creature that player controls, then return
    // that creature to its owner's hand unless its controller has you draw a card."
    let gambit = |both: bool| {
        move |t: &mut TestGame| {
            let bears = [P1, P2].map(|p| t.battlefield(p, "Grizzly Bears"));
            for b in bears {
                t.answer_targets(P0, &[Entity::Object(b)]);
            }
            let gambit = t.hand(P0, "Decoy Gambit");
            t.lands(P0, "Island", 3);
            t.answer_yes(P1, both);
            t.answer_yes(P2, true);
            t.cast(P0, gambit).go();
            t.resolve_all();
            assert_eq!(bears.map(|b| t.on_battlefield(b)), [both, true]);
        }
    };
    assert_eq!(draws(gambit(true)), [[2, 0, 0], [1, 1, 0]]);
    assert_eq!(draws(gambit(false)), [[1, 0, 0], [1, 0, 0]]);
}

#[test]
fn a_card_drawn_for_each_of_several_objects_or_flips_is_one_instruction() {
    cr!("121.2", "121.2a");
    ruling!(
        "Alms Collector",
        "(including instructions to “draw a card for each. . .”)"
    );
    for c in ["Nahiri's Lithoforming", "Yusri, Fortune's Flame"] {
        supported(c);
    }
    // "Sacrifice X lands. For each land sacrificed this way, draw a card. ..."
    let lithoforming = |t: &mut TestGame| {
        let spell = t.hand(P0, "Nahiri's Lithoforming");
        t.lands(P0, "Mountain", 5);
        t.cast(P0, spell).x(3).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Mountain").len(), 2);
    };
    assert_eq!(draws(lithoforming), [[3, 0, 0], [1, 1, 0]]);
    // "Whenever Yusri attacks, choose a number between 1 and 5. Flip that many coins. For each
    // flip you win, draw a card. For each flip you lose, Yusri deals 2 damage to you. ..."
    let yusri = |t: &mut TestGame| {
        let yusri = t.battlefield(P0, "Yusri, Fortune's Flame");
        t.set_step(P0, Step::PrecombatMain);
        t.answer(P0, DecisionKind::Number, Answer::Number(3));
        t.g.dice.loaded_coins.extend([true, false, true]);
        t.attack(&[(yusri, Entity::Player(P1))], &[]);
        assert_eq!(t.life(P0), 18);
    };
    assert_eq!(draws(yusri), [[2, 0, 0], [1, 1, 0]]);
}

#[test]
fn a_card_drawn_by_each_ones_controller_is_one_instruction_for_a_player_who_controls_several() {
    cr!("121.2", "121.2a");
    ruling!(
        "Alms Collector",
        "count how many times the word “draw” is used."
    );
    for c in ["Martyr's Cry", "Deathlace", "Master of Ceremonies"] {
        supported(c);
    }
    // "Exile all white creatures. For each creature exiled this way, its controller draws a
    // card." P0 controls one and P2 two; P1's Alms Collector, turned black, isn't exiled.
    let martyrs_cry = |t: &mut TestGame| {
        for alms in t.named_on_battlefield("Alms Collector") {
            t.lands(P1, "Swamp", 1);
            let lace = t.hand(P1, "Deathlace");
            t.cast(P1, lace).target(alms).go();
            t.resolve_all();
        }
        t.battlefield(P0, "Savannah Lions");
        t.battlefield(P2, "Savannah Lions");
        t.battlefield(P2, "White Knight");
        t.lands(P0, "Plains", 2);
        let spell = t.hand(P0, "Martyr's Cry");
        t.cast(P0, spell).go();
        t.resolve_all();
        assert!(t.named_on_battlefield("Savannah Lions").is_empty());
    };
    assert_eq!(draws(martyrs_cry), [[1, 0, 2], [1, 1, 1]]);
    // "For each player who chose secrets, you and that player each draw a card." Both
    // opponents do, so P0 is told to draw two cards and each opponent one.
    let ceremonies = |t: &mut TestGame| {
        t.battlefield(P0, "Master of Ceremonies");
        for p in [P1, P2] {
            t.answer(p, DecisionKind::Option, Answer::Index(2));
        }
        t.set_step(P0, Step::Untap);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
    };
    assert_eq!(draws(ceremonies), [[2, 1, 1], [1, 2, 1]]);
}

#[test]
fn the_draws_of_a_part_that_does_more_than_draw_are_one_instruction_too() {
    // As the user decided such parts are read (kept on Dec 24): read as a sequence for each
    // opponent, they'd be separate draws of one card.
    cr!("121.2", "121.2a");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Alms Collector",
        "count how many times the word “draw” is used."
    );
    for c in [
        "Tempt with Bunnies",
        "Seize the Spotlight",
        "Braids, Arisen Nightmare",
    ] {
        supported(c);
    }
    // "Draw a card and create a 1/1 white Rabbit creature token. Then each opponent may draw a
    // card and create a 1/1 white Rabbit creature token. For each opponent who does, you draw a
    // card and you create a 1/1 white Rabbit creature token." Both opponents do.
    let bunnies = |t: &mut TestGame| {
        t.answer_yes(P1, true);
        t.answer_yes(P2, true);
        t.lands(P0, "Plains", 3);
        let spell = t.hand(P0, "Tempt with Bunnies");
        t.cast(P0, spell).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Rabbit Token").len(), 5);
    };
    assert_eq!(draws(bunnies), [[3, 1, 1], [2, 2, 1]]);
    // "For each player who chose fortune, you draw a card and create a Treasure token." Both
    // opponents do.
    let spotlight = |t: &mut TestGame| {
        for p in [P1, P2] {
            t.answer(p, DecisionKind::Option, Answer::Index(1));
        }
        t.lands(P0, "Mountain", 3);
        let spell = t.hand(P0, "Seize the Spotlight");
        t.cast(P0, spell).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Treasure Token").len(), 2);
    };
    assert_eq!(draws(spotlight), [[2, 0, 0], [1, 1, 0]]);
    // "At the beginning of your end step, you may sacrifice an artifact, creature, [...]. If
    // you do, each opponent may sacrifice a permanent of their choice that shares a card type
    // with it. For each opponent who doesn't, that player loses 2 life and you draw a card."
    // P0 sacrifices a land; neither opponent has one.
    let braids = |t: &mut TestGame| {
        t.battlefield(P0, "Braids, Arisen Nightmare");
        let swamp = t.battlefield(P0, "Swamp");
        t.set_step(P0, Step::PostcombatMain);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(swamp)]);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!([P1, P2].map(|p| t.life(p)), [18, 18]);
    };
    assert_eq!(draws(braids), [[2, 0, 0], [1, 1, 0]]);
}

/// "When this creature enters, surveil 2. Then for each card you put on top of your library,
/// you draw a card and you lose 3 life.": both cards are drawn, then 6 life is lost, once.
#[test]
fn starving_revenants_draws_for_each_card_left_on_top_are_one_instruction() {
    cr!("121.2", "121.2a", "608.2c");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Alms Collector",
        "count how many times the word “draw” is used."
    );
    for c in ["Starving Revenant", "Exquisite Blood"] {
        supported(c);
    }
    let revenant = |t: &mut TestGame| {
        // The default keeps both cards on top.
        t.enter(P0, "Starving Revenant");
        t.resolve_all();
        assert_eq!(t.life(P0), 14);
    };
    assert_eq!(draws(revenant), [[2, 0, 0], [1, 1, 0]]);
    // "Whenever an opponent loses life, you gain that much life." P1's Exquisite Blood
    // triggers once, for 6.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Exquisite Blood");
    t.enter(P0, "Starving Revenant");
    t.settle();
    t.resolve();
    t.settle();
    assert_eq!((t.life(P0), t.stack_len()), (14, 1));
    t.resolve_all();
    assert_eq!(t.life(P1), 26);
}

#[test]
fn damage_dealt_for_each_lost_flip_is_one_event() {
    // As Culmination of Studies's ruling (2021-04-16) says of its own "for each": "all of the
    // damage is dealt as a single event."
    cr!("120.4b", "615.1a");
    interp!("one-deals-is-one-damage-event");
    for c in ["Yusri, Fortune's Flame", "Urza's Armor"] {
        supported(c);
    }
    // "For each flip you lose, Yusri deals 2 damage to you." Two lost flips: 4 damage, of
    // which Urza's Armor ("If a source would deal damage to you, prevent 1 of that damage.")
    // prevents 1, once.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Urza's Armor");
    let yusri = t.battlefield(P0, "Yusri, Fortune's Flame");
    t.set_step(P0, Step::PrecombatMain);
    t.answer(P0, DecisionKind::Number, Answer::Number(3));
    t.g.dice.loaded_coins.extend([false, true, false]);
    t.attack(&[(yusri, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P0), 17);
}
