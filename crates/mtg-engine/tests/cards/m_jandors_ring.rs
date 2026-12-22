//! Jandor's Ring (formerly hand-written; compiled by `src/oracle/patterns/history_last.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn discards_the_last_card_drawn_this_turn() {
    cr!("602.2b", "118.3");
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P0, "Jandor's Ring");
    t.lands(P0, "Plains", 2);
    t.hand(P0, "Lightning Bolt");
    t.library_top(P0, "Grizzly Bears");
    t.g.draw_cards(P0, 1);
    t.g.flush_events();
    t.activate(P0, ring, 0, &[]).unwrap();
    t.resolve();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.in_hand(P0, "Lightning Bolt"));
}

#[test]
fn cant_be_activated_without_that_card_in_hand() {
    cr!("602.2b", "118.3");
    ruling!(
        "Jandor's Ring",
        "If you do not have the card still in your hand, you can’t pay the cost."
    );
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P0, "Jandor's Ring");
    t.lands(P0, "Plains", 2);
    t.hand(P0, "Lightning Bolt");
    // Nothing drawn this turn.
    assert!(t.activate(P0, ring, 0, &[]).is_err());
    assert!(t.in_hand(P0, "Lightning Bolt"));
}

#[test]
fn only_the_last_of_several_cards_drawn() {
    cr!("602.2b", "118.3", "121.2");
    ruling!(
        "Jandor's Ring",
        "If you draw more than one card due to a spell or ability, you must discard the last one of those drawn."
    );
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P0, "Jandor's Ring");
    t.lands(P0, "Plains", 2);
    // Drawn in this order: Grizzly Bears, then Gray Ogre.
    t.library_top(P0, "Gray Ogre");
    t.library_top(P0, "Grizzly Bears");
    t.g.draw_cards(P0, 2);
    t.g.flush_events();
    t.activate(P0, ring, 0, &[]).unwrap();
    t.resolve();
    assert!(t.in_graveyard(P0, "Gray Ogre"));
    assert!(t.in_hand(P0, "Grizzly Bears"));
}

#[test]
fn an_earlier_card_drawn_doesnt_do_once_the_last_one_left_your_hand() {
    cr!("602.2b", "118.3", "400.7");
    ruling!(
        "Jandor's Ring",
        "If you do not have the card still in your hand, you can’t pay the cost."
    );
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P0, "Jandor's Ring");
    t.lands(P0, "Plains", 2);
    t.library_top(P0, "Gray Ogre");
    t.library_top(P0, "Grizzly Bears");
    t.g.draw_cards(P0, 2);
    t.g.flush_events();
    // The last card drawn leaves your hand: the Bears drawn before it don't pay the cost.
    let ogre =
        t.g.player(P0)
            .hand
            .iter()
            .copied()
            .find(|c| t.g.obj(*c).chars.name == "Gray Ogre")
            .unwrap();
    t.g.discard(P0, ogre, None);
    t.g.flush_events();
    assert!(t.activate(P0, ring, 0, &[]).is_err());
    assert!(t.in_hand(P0, "Grizzly Bears"));
}
