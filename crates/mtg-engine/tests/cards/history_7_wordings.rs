//! cards7-history: texts no card has, close to the wordings of `oracle/patterns/history_7.rs`
//! and `history_7_grants.rs`. Each is read as the whole text says (CR 608.2c) or refused.

use super::basic_effects_common::oracle_card;
use super::libraries_7::rich;
use super::structure_seed_common::declare;
use mtg_engine::ability::*;
use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::oracle::{compile, CompileContext};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::TypeLine;
use mtg_engine::*;

/// The abilities of a card with this text; `None` if part of it isn't understood.
fn compiled(type_line: &str, text: &str) -> Option<Vec<Ability>> {
    let tl = TypeLine::parse(type_line);
    let creature = type_line == "Creature";
    let ctx = CompileContext {
        card_name: "Probe",
        full_name: "Probe",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: creature.then_some("1"),
        toughness: creature.then_some("1"),
    };
    let c = compile(text, &ctx);
    c.unsupported.is_empty().then_some(c.abilities)
}

/// Every text of `read` is understood, and none of `refused` is: each is `start`, one of the
/// middles, and `end`.
#[track_caller]
fn only(type_line: &str, start: &str, read: &[&str], refused: &[&str], end: &str) {
    let wrong = |texts: &[&str], understood: bool| -> Vec<String> {
        texts
            .iter()
            .map(|t| format!("{start}{t}{end}"))
            .filter(|t| compiled(type_line, t).is_some() != understood)
            .map(|t| format!("should be understood: {understood}: {t}"))
            .collect()
    };
    let all = [wrong(read, true), wrong(refused, false)].concat();
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}

#[test]
fn counters_put_on_creatures_this_way() {
    cr!("608.2c", "122.6");
    only(
        "Creature",
        "{T}: Put a +1/+1 counter on each creature you control. If you put ",
        &[
            "two or more +1/+1 counters on creatures this way",
            "three or more +1/+1 counters on creatures this way",
        ],
        &[
            "two or more charge counters on creatures this way",
            "two or more +1/+1 counters on artifacts this way",
            "exactly two +1/+1 counters on creatures this way",
            "two or more +1/+1 counters on creatures this turn",
        ],
        ", draw a card.",
    );
    // What the counters were put on isn't said to be creatures.
    only(
        "Creature",
        "{T}: Put a +1/+1 counter on each artifact you control. If you put ",
        &[],
        &["two or more +1/+1 counters on creatures this way"],
        ", draw a card.",
    );
}

#[test]
fn permanents_youve_put_a_counter_on() {
    cr!("608.2c", "122.6");
    only(
        "Creature",
        "{T}: For each ",
        &[
            "permanent you control that you've put a counter on this turn",
            "creature you control that you've put a +1/+1 counter on this turn",
            "creature you control that you've put one or more counters on this turn",
        ],
        &[
            "permanent you control that you've put two counters on this turn",
            "permanent you control that you've put a counter on this game",
            "permanent you control that they've put a counter on this turn",
        ],
        ", create a 1/1 blue Faerie creature token with flying.",
    );
}

#[test]
fn conditions_on_the_games_history() {
    cr!("608.2c", "500.7");
    only(
        "Instant",
        "If ",
        &["this spell is the first spell you've cast this game"],
        &[
            "this spell is the second spell you've cast this game",
            "this spell is the first spell an opponent has cast this game",
            "this spell isn't the first spell cast this game",
        ],
        ", you gain 2 life.",
    );
    only(
        "Creature",
        "At the beginning of your upkeep, if ",
        &[
            "all cards exiled with this creature share a card type",
            "you've begun an extra turn this game",
            "you haven't begun an extra turn this game",
            "you control a Whale and haven't begun an extra turn this game",
        ],
        &[
            "all cards exiled with this creature share a color",
            "all cards exiled with this creature share a creature type",
            "two cards exiled with this creature share a card type",
            "you've begun an extra turn this turn",
            "an opponent hasn't begun an extra turn this game",
            "an opponent controls a Whale and haven't begun an extra turn this game",
        ],
        ", you gain 2 life.",
    );
}

#[test]
fn cards_put_there_from_a_library() {
    cr!("608.2c", "400.7");
    only(
        "Creature",
        "{T}: For each opponent, put a creature card from that player's graveyard that was put there ",
        &["from their library this turn"],
        &[
            "from their library",
            "from your library this turn",
            "from their library last turn",
        ],
        " onto the battlefield under your control.",
    );
}

#[test]
fn exact_amounts_of_life_and_damage() {
    cr!("119.3", "120.3", "603.2");
    only(
        "Creature",
        "Whenever ",
        &[
            "you lose exactly 1 life",
            "you lose exactly 3 life",
            "an opponent loses exactly 1 life",
            "a spell or ability you control causes you to lose exactly 1 life",
            "a spell or ability you control causes an opponent to lose exactly 1 life",
            "a source you control deals exactly 1 damage to you",
            "a source you control deals damage, if at least one permanent or player was dealt exactly 2 of that damage",
        ],
        &[
            "you lose exactly X life",
            "you lose exactly 1 life this turn",
            "a spell or ability you control causes you to gain exactly 1 poison",
            "a source you control deals damage, if at least one permanent or player was dealt exactly 0 of that damage",
            "~ deals combat damage to a player, if at least one permanent or player was dealt exactly 2 of that damage",
            "a source you control deals damage, if at least two players were dealt exactly 2 of that damage",
            "a source you control deals damage, if each permanent or player was dealt exactly 2 of that damage",
        ],
        ", draw a card.",
    );
    // "That damage" is that of the ability's event.
    only(
        "Creature",
        "Whenever you draw a card, if ",
        &[],
        &["at least one permanent or player was dealt exactly 2 of that damage"],
        ", you gain 1 life.",
    );
}

#[test]
fn cards_exiled_from_a_library() {
    cr!("603.2c", "608.2c");
    only(
        "Creature",
        "Whenever a spell or ability you control causes one or more ",
        &[
            "cards to be exiled from an opponent's library",
            "cards to be exiled from your library",
            "creature cards to be exiled from an opponent's library",
        ],
        &[
            "cards to be exiled from an opponent's hand",
            "cards to be exiled from their owners' libraries",
            "cards to be exiled from the top of an opponent's library",
            "cards to be milled from an opponent's library",
        ],
        ", you may play those cards until the end of your next turn.",
    );
    only(
        "Creature",
        "Whenever a spell or ability you control causes one or more cards to be exiled from an opponent's library, ",
        &[
            "you may play those cards this turn",
            "that player may play those cards this turn",
        ],
        &[
            "you may play one of those cards this turn",
            "you may play those cards until the end of their next turn",
        ],
        ".",
    );
}

#[test]
fn done_at_random() {
    cr!("701.9b", "705.1", "706.1");
    only(
        "Creature",
        "Whenever ",
        &[
            "you discard one or more cards at random",
            "an opponent discards one or more cards at random",
            "you choose one or more targets at random",
            "you flip one or more coins",
            "you discard one or more cards at random, flip one or more coins, or roll one or more dice",
            "you discard one or more cards at random, flip a coin, or roll a die",
        ],
        &[
            "you discard two or more cards at random",
            "you discard one or more cards at random, flip one or more coins, or an opponent rolls one or more dice",
            "you discard one or more cards at random, flip one or more coins, and roll one or more dice",
            "you select one or more players at random",
        ],
        ", draw a card.",
    );
}

#[test]
fn the_value_of_x_becomes() {
    cr!("107.3", "608.2c");
    only(
        "Creature",
        "Whenever you cast a permanent spell with {X} in its mana cost, you may have the value of X become ",
        &["5", "0"],
        &["5 or more", "5 or 6", "that spell's mana value", "twice X"],
        ".",
    );
    // No spell or ability to be X of.
    only(
        "Creature",
        "",
        &["Whenever you activate an ability with {X} in its activation cost that isn't a mana ability, "],
        &[
            "Whenever you gain life, ",
            "Whenever this creature attacks, ",
            "{T}: ",
            "Whenever a creature enters, ",
            // (Which would include mana abilities.)
            "Whenever you activate an ability with {X} in its activation cost, ",
        ],
        "you may have the value of X become 5.",
    );
}

/// A game with P0's enchantment with this text, plenty of mana for P0 and lands to draw.
fn with_enchantment(text: &str) -> TestGame {
    let mut t = TestGame::new(2);
    t.custom(
        P0,
        oracle_card("Test Aura", "Enchantment", text),
        Zone::Battlefield,
    );
    for _ in 0..8 {
        t.library_top(P0, "Forest");
    }
    rich(&mut t, P0);
    t
}

#[test]
fn x_of_the_ability_that_was_activated() {
    cr!("107.3e", "107.3k");
    let of_abilities =
        "activate an ability with {X} in its activation cost that isn't a mana ability";
    for text in [
        format!("Whenever you {of_abilities}, draw X cards."),
        format!("Whenever you cast a permanent spell with {{X}} in its mana cost or {of_abilities}, draw X cards."),
    ] {
        // "{X}: Until end of turn, creatures you control have base power and toughness X/X".
        let mut t = with_enchantment(&text);
        let m = t.battlefield(P0, "Mirror Entity");
        t.answer(P0, DecisionKind::X, Answer::Number(3));
        t.activate(P0, m, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!((t.hand_size(P0), t.pt(m)), (3, (3, 3)), "{text}");
    }
    let mut t = with_enchantment(&format!(
        "Whenever you cast a permanent spell with {{X}} in its mana cost or {of_abilities}, draw X cards."
    ));
    let c = t.hand(P0, "Endless One");
    t.cast(P0, c).x(2).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.pt(c)), (2, (2, 2)));
}

#[test]
fn as_many_as_the_coins_flipped() {
    cr!("608.2h", "603.2c", "705.2");
    // "Flip three coins", two of them won.
    let mut t = with_enchantment("Whenever you flip one or more coins, draw that many cards.");
    let g = t.battlefield(P0, "Goblin Traprunner");
    t.g.dice.loaded_coins.extend([true, false, true]);
    declare(&mut t, &[(g, P1.into())]);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
    let tokens = t.named_on_battlefield("Goblin Token").len();
    assert_eq!((t.hand_size(P0), tokens), (3, 2));
}

#[test]
fn the_first_spell_of_the_game_as_you_cast_it() {
    cr!("603.4", "112.1");
    let text = "When you cast this spell, if this spell is the first spell you've cast this game, draw a card.";
    let mut t = TestGame::new(2);
    let [a, b] = [(); 2].map(|()| {
        let mut d = oracle_card("Test Herald", "Artifact", text);
        d.faces[0].chars.mana_cost = card("Memnite").faces[0].chars.mana_cost.clone();
        t.custom(P0, d, Zone::Hand(P0))
    });
    for (c, hand) in [(a, 2), (b, 1)] {
        t.cast(P0, c).go();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand);
        assert!(t.on_battlefield(c));
    }
}

#[test]
fn a_counter_on_a_player_and_when_they_lose() {
    cr!("122.1", "611.2b", "603.7d");
    let end = " for as long as they have a contract counter, when they lose the game, for each artifact and creature they controlled, create a token that's a copy of it.";
    only(
        "Creature",
        "Whenever this creature deals combat damage to ",
        &[
            "a player,",
            "a player who doesn't have a contract counter,",
            "a player who has a contract counter,",
        ],
        &[
            "a player who doesn't have a card in hand,",
            "a player who has three contract counters,",
            "a creature,",
        ],
        end,
    );
    only(
        "Creature",
        "Whenever this creature deals combat damage to a player, for as long as they have a contract counter, ",
        &["when they lose the game, for each creature they controlled, create a token that's a copy of it"],
        &[
            "when they win the game, for each creature they controlled, create a token that's a copy of it",
            "when they lose the game, for each creature they owned, create a token that's a copy of it",
            "when they lose the game, for each creature card in their graveyard they controlled, create a token that's a copy of it",
            "when they lose the game, for each creature they controlled, they create a token that's a copy of it",
        ],
        ".",
    );
    only(
        "Creature",
        "{T}: Target player gets ",
        &["a contract counter", "two contract counters"],
        &["a +1/+1 counter", "a loyalty counter"],
        ".",
    );
}

#[test]
fn the_first_spell_with_assist_and_when_you_cast_it() {
    cr!("702.132a", "603.4");
    only(
        "Creature",
        "",
        &["The first spell you cast during each of your turns has assist. When you cast that spell, if another player spent mana to cast it, "],
        &[
            "The first spell you cast each turn has assist. When you cast that spell, if another player spent mana to cast it, ",
            "The first spell you cast during each of your turns has assist. When you cast that spell, if no other player spent mana to cast it, ",
            "The first spell you cast during each of your turns has assist. When you cast that spell, if an opponent spent mana to cast it, ",
            "The first spell you cast during each of your turns has assist. Whenever you cast a spell, if another player spent mana to cast it, ",
        ],
        "you and that player each draw a card.",
    );
}

#[test]
fn the_next_spells_with_undaunted() {
    cr!("611.2f", "702.125a");
    only(
        "Creature",
        "When this creature enters, the next ",
        &[
            "artifact creature spell you cast this turn has undaunted",
            "Spacecraft spell you cast this turn has undaunted",
            "artifact creature spell and the next Spacecraft spell you cast this turn have undaunted",
            "instant spell and the next sorcery spell you cast this turn each have undaunted",
        ],
        &[
            "artifact creature spell and the next Spacecraft spell you cast have undaunted",
            "artifact creature spell and the next Spacecraft spell you cast this turn has undaunted",
            "artifact creature spell and the next Spacecraft spell an opponent casts this turn have undaunted",
            "two artifact creature spells you cast this turn have undaunted",
        ],
        ".",
    );
}

#[test]
fn mana_spent_this_turn() {
    cr!("106.6", "603.7a");
    only(
        "Artifact",
        "{T}: Add one mana of any color. When you spend this mana to cast ",
        &[
            "an Aura spell this turn",
            "an Aura spell",
            "a creature spell this turn",
        ],
        &[
            "an Aura spell next turn",
            "an Aura spell this turn or your next turn",
            "an Aura spell during combat this turn",
        ],
        ", draw a card.",
    );
    only(
        "Artifact",
        "{T}: Add {C}. When you spend this mana to cast ",
        &["a spell or activate an ability"],
        &[
            "a spell this turn or activate an ability",
            "a spell or activate an ability this turn",
        ],
        ", copy that spell or ability. You may choose new targets for the copy.",
    );
}

/// "Of a source with the chosen name" is about an object in any zone; "of a permanent" isn't.
#[test]
fn abilities_of_a_source_with_the_chosen_name() {
    cr!("602.1", "109.2");
    let choose = "As this creature enters, choose a nonland card name.\nWhenever an opponent activates an ability of ";
    only(
        "Creature",
        choose,
        &[
            "a source with the chosen name",
            "a permanent with the chosen name",
        ],
        &["a source", "a source they control"],
        ", that player loses 3 life.",
    );
    let zone = |what: &str| {
        let text = format!("{choose}{what} with the chosen name, that player loses 3 life.");
        format!("{:?}", compiled("Creature", &text).unwrap()).contains("Permanent")
    };
    assert!(!zone("a source"));
    assert!(zone("a permanent"));
}
