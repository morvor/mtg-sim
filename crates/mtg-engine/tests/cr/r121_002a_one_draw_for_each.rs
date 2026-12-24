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
    cr!("121.2", "121.2a", "616.1g");
    ruling!(
        "Alms Collector",
        "To determine whether a player is instructed to draw multiple once or instructed multiple times to draw one card, count how many times the word “draw” is used."
    );
    for c in ["Alms Collector", "Refurbished Familiar", "Garruk, Veiled Butcher"] {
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
fn a_card_drawn_for_each_of_several_objects_or_flips_is_one_instruction() {
    cr!("121.2", "121.2a", "616.1g");
    ruling!("Alms Collector", "(including instructions to “draw a card for each. . .”)");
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
    cr!("121.2", "121.2a", "121.2c", "616.1g");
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
