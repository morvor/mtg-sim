//! The top card of a library that an effect keeps revealed (CR 401.5) while one action is
//! done to the library in steps: a card that's on top only between two of them isn't revealed.
//! Cards shuffled into the library aren't on top of it first, and neither is a card before
//! others are put on top of it in the order chosen. Each of several cards drawn is revealed
//! before it's drawn, though, also when they're drawn as part of what's done instead of
//! simultaneous events.

use crate::r614_audit_common::{cast_resolve, mana_for, obj, supported};
use mtg_engine::decision::Answer;
use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The cards revealed on top of `p`'s library, by an effect that keeps its top card revealed,
/// since event `from`, and the cards `p` drew since then (each as the object it is now).
fn revealed_and_drawn(t: &TestGame, p: PlayerId, from: usize) -> (Vec<ObjectId>, Vec<ObjectId>) {
    let (mut revealed, mut drawn) = (Vec::new(), Vec::new());
    for e in &t.g.turn_events[from..] {
        match e {
            Event::Custom {
                name,
                player: Some(q),
                obj: Some(o),
                ..
            } if name == mtg_engine::zones::TOP_REVEALED && *q == p => {
                revealed.push(t.g.current(*o))
            }
            Event::Drew { player, card, .. } if *player == p => drawn.push(t.g.current(*card)),
            _ => {}
        }
    }
    (revealed, drawn)
}

/// Every card `p` drew since event `from`, `n` of them, was revealed on top of their library
/// first, then the card on top now was, and no other card was.
fn assert_only_tops_revealed(t: &TestGame, p: PlayerId, from: usize, n: usize, what: &str) {
    let (revealed, mut expected) = revealed_and_drawn(t, p, from);
    assert_eq!(expected.len(), n, "{what}: {p}\n{}", t.dump_log());
    expected.push(t.g.library_top(p).expect("a card"));
    assert_eq!(revealed, expected, "{what}: {p}\n{}", t.dump_log());
}

#[test]
fn cards_shuffled_into_a_library_arent_revealed_on_top_of_it_first() {
    cr!("401.5", "701.24a");
    supported("Goblin Spy");
    let me = Entity::Player(P0);
    for (spell, targets, drawn) in [
        // "Target player shuffles their graveyard into their library."
        ("Reminisce", vec![me], 0),
        // "... Shuffle Beacon of Immortality into its owner's library."
        ("Beacon of Immortality", vec![me], 0),
        // "Each player shuffles their hand and graveyard into their library, then draws seven
        // cards. ..."
        ("Time Reversal", vec![], 7),
    ] {
        supported(spell);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        // "Play with the top card of your library revealed."
        t.battlefield(P0, "Goblin Spy");
        for c in ["Shock", "Opt"] {
            t.graveyard(P0, c);
            t.hand(P0, c);
        }
        t.resolve_all();
        let from = t.g.turn_events.len();
        cast_resolve(&mut t, P0, spell, &targets);
        assert_only_tops_revealed(&t, P0, from, drawn, spell);
    }
}

#[test]
fn each_card_drawn_instead_of_losing_together_is_revealed_first() {
    cr!("401.5", "121.2", "614.6", "704.3");
    ruling!(
        "Field of Dreams",
        "When playing with the top card of your library revealed, if an effect tells you to draw several cards, reveal each one before you draw it."
    );
    supported("Field of Dreams");
    supported("Lich's Mirror");
    // P0 and P1 would lose the game at the same time, each with "If you would lose the game,
    // instead shuffle your hand, your graveyard, and all permanents you own into your library,
    // then draw seven cards and your life total becomes 20." The cards they shuffle in aren't
    // revealed first; each card they draw is (P2's "Players play with the top card of their
    // libraries revealed.").
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P2, "Field of Dreams");
    for p in [P0, P1] {
        t.battlefield(p, "Lich's Mirror");
        t.battlefield(p, "Hill Giant");
        t.hand(p, "Shock");
        t.graveyard(p, "Opt");
    }
    t.resolve_all();
    let from = t.g.turn_events.len();
    for p in [P0, P1] {
        t.g.players[p.idx()].life = 0;
    }
    t.resolve_all();
    for p in [P0, P1] {
        assert_eq!(t.life(p), 20, "{p}");
        assert_only_tops_revealed(&t, p, from, 7, "Lich's Mirror");
    }
    assert_eq!(revealed_and_drawn(&t, P2, from), (vec![], vec![]));
}

#[test]
fn no_card_is_revealed_before_those_put_on_top_in_the_order_chosen() {
    cr!("401.5", "701.24b");
    supported("Goblin Spy");
    // "... then shuffle and put those cards on top in any order." is one action (as the
    // rulings of Vampiric Tutor and Mystical Tutor say of "shuffle and put the card on top"),
    // so the card that's on top of the shuffled library before the found cards are isn't
    // revealed, not even while their order is chosen.
    for (spell, x) in [("Congregation at Dawn", 0), ("Insidious Dreams", 2)] {
        supported(spell);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Goblin Spy");
        let found = [
            t.library_top(P0, "Hill Giant"),
            t.library_top(P0, "Craw Wurm"),
        ];
        t.library_top(P0, "Shock");
        for c in ["Opt", "Forest"] {
            t.hand(P0, c);
        }
        t.resolve_all();
        let card = t.hand(P0, spell);
        mana_for(&mut t, P0, spell);
        t.cast(P0, card).x(x).go();
        t.answer_choose(P0, &found.map(Entity::Object));
        t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
        let from = t.g.turn_events.len();
        t.resolve_all();
        let library = &t.g.player(P0).library;
        let top: Vec<ObjectId> = library.iter().rev().take(2).copied().collect();
        let found = found.map(|c| t.g.current(c));
        assert_eq!(top, [found[1], found[0]], "{spell}\n{}", t.dump_log());
        assert_only_tops_revealed(&t, P0, from, 0, spell);
    }
}

#[test]
fn only_the_card_doomsday_leaves_on_top_is_revealed_there() {
    cr!("401.5", "608.2c");
    supported("Doomsday");
    // "Search your library and graveyard for five cards and exile the rest. Put the chosen
    // cards on top of your library in any order. ..." Once the rest are exiled, the Giant is on
    // top of the library, so it's revealed; then the five cards are put there by one
    // instruction, so none but the one on top then is.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Goblin Spy");
    let wurm = t.library_top(P0, "Craw Wurm");
    let giant = t.library_top(P0, "Hill Giant");
    t.library_top(P0, "Shock");
    let others = ["Opt", "Island", "Swamp"].map(|c| t.graveyard(P0, c));
    t.resolve_all();
    let mut chosen = vec![wurm, giant];
    chosen.extend(others);
    t.answer_choose(P0, &chosen.iter().map(|c| obj(*c)).collect::<Vec<_>>());
    t.answer(
        P0,
        DecisionKind::Order,
        Answer::Indices(vec![0, 1, 2, 3, 4]),
    );
    let from = t.g.turn_events.len();
    cast_resolve(&mut t, P0, "Doomsday", &[]);
    assert_eq!(t.library_size(P0), 5, "{}", t.dump_log());
    let (revealed, _) = revealed_and_drawn(&t, P0, from);
    assert_eq!(
        revealed,
        [giant, wurm].map(|c| t.g.current(c)),
        "{}",
        t.dump_log()
    );
    assert_eq!(t.g.library_top(P0), Some(t.g.current(wurm)));
}
