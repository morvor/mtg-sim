//! CR 121.2, 614.6, 608.2c: which cards were "drawn this way" once replacement effects have
//! had their say. An instruction to draw counts what was actually drawn as it was followed
//! (Ancient Excavation's ruling), so "draw two cards instead" counts two; "you drew a card
//! this way" is about you, so a draw another player made in your place isn't one of yours.

use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 casts Ancient Excavation ("Draw cards equal to the number of cards in your hand, then
/// discard a card for each card drawn this way.") with `n` other cards in hand; `who` controls
/// `other`. Returns the cards in P0's hand, P0's cards discarded, and the cards in P1's hand.
fn excavation(n: usize, who: PlayerId, other: &str) -> (usize, usize, usize) {
    let mut t = TestGame::new(2);
    t.lands(P0, "Underground Sea", 4);
    t.battlefield(who, other);
    let excavation = t.hand(P0, "Ancient Excavation");
    for _ in 0..n {
        t.hand(P0, "Hill Giant");
    }
    t.cast(P0, excavation).go();
    t.resolve_all();
    // The spell itself is in the graveyard too.
    let discarded = t.graveyard_size(P0) - 1;
    (t.hand_size(P0), discarded, t.hand_size(P1))
}

#[test]
fn each_card_drawn_because_of_a_replaced_draw_was_drawn_this_way() {
    cr!("121.2", "121.6b", "608.2c");
    ruling!(
        "Ancient Excavation",
        "The number of cards that you actually drew is what determines how many cards you discard."
    );
    // Thought Reflection: "If you would draw a card, draw two cards instead."
    assert_eq!(excavation(1, P0, "Thought Reflection"), (1, 2, 0));
    assert_eq!(excavation(2, P0, "Thought Reflection"), (2, 4, 0));
    // Read the Runes: a card discarded (or a permanent sacrificed) for each of them.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thought Reflection");
    t.lands(P0, "Island", 2);
    let runes = t.hand(P0, "Read the Runes");
    t.cast(P0, runes).x(1).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (0, 3));
    // Rise of the Deathbringer: two draws, four cards, 4 life.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thought Reflection");
    t.lands(P0, "Swamp", 5);
    t.battlefield(P0, "Grizzly Bears");
    let rise = t.hand(P0, "Rise of the Deathbringer");
    t.cast(P0, rise).modes(&[0]).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (4, 16));
    // Messenger Jays: one vote for quill draws two cards and discards two.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thought Reflection");
    t.hand(P0, "Hill Giant");
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    let jays = t.enter(P0, "Messenger Jays");
    t.resolve_all();
    assert_eq!(t.counters(jays, "+1/+1"), 1);
    assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (1, 2));
}

#[test]
fn each_card_an_opponent_drew_this_way_is_counted() {
    cr!("121.2c", "121.6b", "608.2c");
    // Communal Brewing: "any number of target opponents each draw a card. Put an ingredient
    // counter on ~, then put an ingredient counter on it for each card drawn this way."
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Thought Reflection");
    t.answer_targets(P0, &[Entity::Player(P1), Entity::Player(P2)]);
    let brewing = t.enter(P0, "Communal Brewing");
    t.resolve_all();
    assert_eq!((t.hand_size(P1), t.hand_size(P2)), (2, 1));
    assert_eq!(t.counters(brewing, "ingredient"), 4);
    // Struggle for Project Purity: "each opponent draws a card. You draw a card for each card
    // drawn this way."
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Thought Reflection");
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.enter(P0, "Struggle for Project Purity");
    t.advance_to(P2, Step::End);
    t.advance_to(P0, Step::Upkeep);
    let before = [P0, P1, P2].map(|p| t.library_size(p));
    t.resolve_all();
    let after = [P0, P1, P2].map(|p| t.library_size(p));
    assert_eq!(
        [0, 1, 2].map(|i| before[i] - after[i]),
        [3, 2, 1],
        "{}",
        t.dump_log()
    );
}

#[test]
fn the_cards_they_drew_this_way_are_that_players() {
    cr!("121.2", "614.6", "608.2c");
    // Malignant Growth: "that player draws an additional card for each growth counter on ~,
    // then ~ deals damage to the player equal to the number of cards they drew this way."
    for (who, other, life) in [
        // P1 draws two cards instead of one.
        (P1, "Thought Reflection", 18),
        // P1 skips the draw and P0 draws: P1 drew no card this way.
        (P0, "Notion Thief", 20),
    ] {
        let mut t = TestGame::new(2);
        let growth = t.battlefield(P0, "Malignant Growth");
        t.g.add_counters(Entity::Object(growth), "growth", 1, None);
        t.battlefield(who, other);
        t.advance_to(P1, Step::Draw);
        t.resolve_all();
        assert_eq!(t.life(P1), life, "{other}");
    }
    // Truce: "For each card less than two a player draws this way, that player gains 2 life."
    // P0 draws one card, which Thought Reflection makes two; P1 draws one; P2 draws none.
    let mut t = TestGame::new(3);
    t.lands(P0, "Plains", 3);
    t.battlefield(P0, "Thought Reflection");
    let truce = t.hand(P0, "Truce");
    for (p, n) in [(P0, 1), (P1, 1)] {
        t.answer_yes(p, true);
        t.answer(p, DecisionKind::Number, Answer::Number(n));
    }
    t.answer_yes(P2, false);
    t.cast(P0, truce).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (2, 1));
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 22, 24]);
}

#[test]
fn a_card_another_player_drew_instead_was_drawn_this_way() {
    cr!("608.2c", "614.6");
    interp!("cards-drawn-this-way-whoever-drew-them");
    // Notion Thief: "If an opponent would draw a card ..., instead that player skips that
    // draw and you draw a card."
    assert_eq!(excavation(2, P1, "Notion Thief"), (0, 2, 2));
    // Alms Collector: "If an opponent would draw two or more cards, instead you and that
    // player each draw a card." Two cards were drawn.
    assert_eq!(excavation(2, P1, "Alms Collector"), (1, 2, 1));
    // The Onslaught FAQ's own example: Plagiarize ("Until end of turn, if target player would
    // draw a card, instead that player skips that draw and you draw a card.") and Read the
    // Runes.
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 3);
    t.lands(P1, "Island", 4);
    let runes = t.hand(P0, "Read the Runes");
    for _ in 0..3 {
        t.hand(P0, "Hill Giant");
    }
    let plagiarize = t.hand(P1, "Plagiarize");
    t.cast(P1, plagiarize).target(P0).go();
    t.resolve_all();
    // P0 declines to sacrifice anything.
    t.cast(P0, runes).x(2).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 2));
}

#[test]
fn whether_you_drew_a_card_this_way() {
    cr!("608.2c", "614.6", "121.2");
    // Trade Route Envoy: "draw a card if you control a creature with a counter on it. If you
    // don't draw a card this way, put a +1/+1 counter on ~."
    for (who, other, drawn, counters) in [
        (P0, "Thought Reflection", 2, 0),
        // P1 draws instead: P0 doesn't draw a card.
        (P1, "Notion Thief", 0, 1),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.add_counters(Entity::Object(bears), "+1/+1", 1, None);
        t.battlefield(who, other);
        let envoy = t.enter(P0, "Trade Route Envoy");
        t.resolve_all();
        assert_eq!(t.hand_size(P0), drawn, "{other}");
        assert_eq!(t.counters(envoy, "+1/+1"), counters, "{other}");
    }
    // B'Elanna Torres, Scrapper: "If an artifact card is revealed this way, draw a card. If
    // you don't draw a card this way, put two +1/+1 counters on ~."
    for (who, other, drawn, counters) in [(P0, "Forest", 1, 0), (P1, "Notion Thief", 0, 2)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", 2);
        t.battlefield(who, other);
        let torres = t.battlefield(P0, "B'Elanna Torres, Scrapper");
        t.library_top(P0, "Ornithopter");
        t.answer_yes(P0, true);
        t.activate(P0, torres, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), drawn, "{other}\n{}", t.dump_log());
        assert_eq!(t.counters(torres, "+1/+1"), counters, "{other}");
    }
}

#[test]
fn a_dredged_draw_isnt_a_card_drawn_this_way() {
    cr!("614.6", "614.11", "702.52a", "608.2c");
    interp!("cards-drawn-this-way-whoever-drew-them");
    interp!("put-a-card-this-way-asks-where-it-went");
    ruling!(
        "Ancient Excavation",
        "The number of cards drawn this way might not be equal to the number of cards in your hand (for example, if you apply Necroplasm’s dredge ability instead of drawing one of those cards)."
    );
    // Ancient Excavation with two other cards in hand: Necroplasm (dredge 2) returns instead of
    // the first draw, the second card is drawn, and one card is discarded.
    for (dredge, drawn) in [(false, 2), (true, 1)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Underground Sea", 4);
        t.graveyard(P0, "Necroplasm");
        let excavation = t.hand(P0, "Ancient Excavation");
        for _ in 0..2 {
            t.hand(P0, "Hill Giant");
        }
        t.answer_yes(P0, dredge);
        t.answer_yes(P0, false);
        let library = t.library_size(P0);
        t.cast(P0, excavation).go();
        t.resolve_all();
        let milled = if dredge { 2 } else { 0 };
        assert_eq!(library - t.library_size(P0), drawn + milled, "{dredge}");
        // Two cards came to the hand either way, and `drawn` were discarded.
        assert_eq!(t.hand_size(P0), 4 - drawn, "{dredge}");
    }
    // "If you don't draw a card this way" (B'Elanna Torres, Scrapper, with an artifact card
    // revealed) and "If you didn't draw cards this way" (Mr. Foxglove): a draw replaced by
    // dredge, or by Underrealm Lich's "put one into your hand", isn't one.
    for (dredge, lich) in [(false, false), (true, false), (false, true)] {
        let replaced = dredge || lich;
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", 2);
        if lich {
            t.battlefield(P0, "Underrealm Lich");
        } else {
            t.graveyard(P0, "Necroplasm");
        }
        let torres = t.battlefield(P0, "B'Elanna Torres, Scrapper");
        t.library_top(P0, "Ornithopter");
        // Revealing the card, then dredging or not.
        t.answer_yes(P0, true);
        if !lich {
            t.answer_yes(P0, dredge);
        }
        t.activate(P0, torres, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 1, "{dredge} {lich}");
        let counters = if replaced { 2 } else { 0 };
        assert_eq!(t.counters(torres, "+1/+1"), counters, "{dredge} {lich}");
        let dredged = t.g.find_in_zone(Zone::Hand(P0), "Necroplasm").len();
        assert_eq!(dredged, usize::from(dredge), "{lich}");

        // Mr. Foxglove: P1 has one card more, so P0 draws one.
        let mut t = TestGame::new(2);
        if lich {
            t.battlefield(P0, "Underrealm Lich");
        } else {
            t.graveyard(P0, "Necroplasm");
        }
        let fox = t.battlefield(P0, "Mr. Foxglove");
        let giant = t.hand(P0, "Hill Giant");
        t.advance_to(P0, Step::PrecombatMain);
        while t.hand_size(P1) < t.hand_size(P0) + 1 {
            t.hand(P1, "Llanowar Elves");
        }
        let hand = t.hand_size(P0);
        if !lich {
            t.answer_yes(P0, dredge);
        }
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(giant)]);
        t.attack(&[(fox, Entity::Player(P1))], &[]);
        let put = t.named_on_battlefield("Hill Giant").len();
        assert_eq!(
            put,
            usize::from(replaced),
            "{dredge} {lich}\n{}",
            t.dump_log()
        );
        assert_eq!(t.hand_size(P0), hand + 1 - put, "{dredge} {lich}");
    }
}

#[test]
fn a_player_who_cant_draw_didnt_draw_this_way() {
    cr!("101.2", "608.2c");
    ruling!(
        "Spirit of the Labyrinth",
        "You can draw a maximum of one card on each player's turn. Subsequent card draws are ignored."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(Entity::Object(bears), "+1/+1", 1, None);
    t.battlefield(P1, "Spirit of the Labyrinth");
    let first = t.enter(P0, "Trade Route Envoy");
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.counters(first, "+1/+1")), (1, 0));
    let second = t.enter(P0, "Trade Route Envoy");
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.counters(second, "+1/+1")), (1, 1));
}

#[test]
fn if_you_draw_one_or_more_cards_this_way() {
    cr!("608.2c", "614.6");
    // Mr. Foxglove: "draw cards equal to the number of cards in defending player's hand minus
    // the number of cards in your hand. If you didn't draw cards this way, you may put a
    // creature card from your hand onto the battlefield."
    for (other, drawn, bears) in [("Grizzly Bears", 2, 0), ("Notion Thief", 0, 1)] {
        let mut t = TestGame::new(2);
        let fox = t.battlefield(P0, "Mr. Foxglove");
        let giant = t.hand(P0, "Hill Giant");
        for _ in 0..3 {
            t.hand(P1, "Llanowar Elves");
        }
        t.battlefield(P1, other);
        t.advance_to(P0, Step::PrecombatMain);
        let before = t.hand_size(P0) - 1;
        assert_eq!(before, 0);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(giant)]);
        t.attack(&[(fox, Entity::Player(P1))], &[]);
        assert_eq!(t.hand_size(P0), 1 + drawn - bears, "{other}");
        assert_eq!(t.named_on_battlefield("Hill Giant").len(), bears, "{other}");
    }
    // Transcendent Archaic: "you may draw X cards, where X is the number of colors of mana
    // spent to cast this spell. If you draw one or more cards this way, discard two cards."
    for (other, hand, discarded) in [("Grizzly Bears", 3, 2), ("Notion Thief", 3, 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, other);
        t.lands(P0, "Island", 6);
        t.lands(P0, "Swamp", 1);
        let archaic = t.hand(P0, "Transcendent Archaic");
        for _ in 0..3 {
            t.hand(P0, "Hill Giant");
        }
        t.answer_yes(P0, true);
        t.cast(P0, archaic).go();
        t.resolve_all();
        assert_eq!(t.graveyard_size(P0), discarded, "{other}");
        assert_eq!(t.hand_size(P0), hand, "{other}");
    }
}

#[test]
fn when_you_draw_that_many_cards_is_about_your_draws() {
    cr!("603.12", "614.6");
    ruling!(
        "The Royal Scions",
        "If you draw fewer than four cards while resolving the last ability of The Royal Scions, its reflexive triggered ability doesn't trigger."
    );
    ruling!(
        "The Royal Scions",
        "its reflexive triggered ability still triggers only once, even if you draw eight cards."
    );
    // "Draw four cards. When you do, ~ deals damage to any target equal to the number of cards
    // in your hand."
    for (who, other, hands, life) in [
        (P0, "Thought Reflection", (9, 0), 11),
        // P1 draws the four cards: P0 draws none (and has a card in hand to deal damage for).
        (P1, "Notion Thief", (1, 4), 20),
    ] {
        let mut t = TestGame::new(2);
        t.hand(P0, "Hill Giant");
        let scions = t.battlefield(P0, "The Royal Scions");
        t.g.add_counters(Entity::Object(scions), "loyalty", 8, None);
        t.battlefield(who, other);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.activate(P0, scions, 2, &[]).unwrap();
        t.resolve_all();
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), hands, "{other}");
        assert_eq!(t.life(P1), life, "{other}");
    }
}
