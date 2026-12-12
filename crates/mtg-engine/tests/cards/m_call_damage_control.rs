//! Call Damage Control (formerly hand-written; compiled by `src/oracle/patterns/target_description_modes.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn returns_the_targets_of_the_chosen_modes() {
    cr!("700.2");
    let mut t = TestGame::new(2);
    let sol = t.graveyard(P0, "Sol Ring");
    let bear = t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P0, "Forest");
    t.lands(P0, "Forest", 2);
    let s = t.hand(P0, "Call Damage Control");
    t.cast(P0, s)
        .modes(&[0, 1])
        .targets(&[Entity::Object(sol)])
        .targets(&[Entity::Object(bear)])
        .go();
    t.resolve();
    assert!(t.in_hand(P0, "Sol Ring"));
    assert!(t.in_hand(P0, "Grizzly Bears"));
    assert!(t.in_graveyard(P0, "Forest"));
}

#[test]
fn the_cards_are_returned_together() {
    // "Return those cards" is one instruction about every chosen mode's target, performed
    // as one action (CR 608.2c, 608.2f): the cards leave the graveyard together, so
    // Tormod's "Whenever one or more cards leave your graveyard" triggers once (CR 603.2c),
    // not once for each mode.
    cr!("608.2c", "608.2f", "603.2c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tormod, the Desecrator");
    let sol = t.graveyard(P0, "Sol Ring");
    let bear = t.graveyard(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 2);
    let s = t.hand(P0, "Call Damage Control");
    t.cast(P0, s)
        .modes(&[0, 1])
        .targets(&[Entity::Object(sol)])
        .targets(&[Entity::Object(bear)])
        .go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Sol Ring"));
    assert!(t.in_hand(P0, "Grizzly Bears"));
    let tokens =
        t.g.permanents_controlled_by(P0)
            .into_iter()
            .filter(|&o| t.g.obj(o).is_token())
            .count();
    assert_eq!(tokens, 1);
}

#[test]
fn an_illegal_target_is_left_out() {
    // Each mode's target is checked as the spell resolves (CR 608.2b): a card that left the
    // graveyard isn't among "those cards".
    cr!("608.2b", "700.2");
    let mut t = TestGame::new(2);
    let sol = t.graveyard(P0, "Sol Ring");
    let bear = t.graveyard(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 2);
    let s = t.hand(P0, "Call Damage Control");
    t.cast(P0, s)
        .modes(&[0, 1])
        .targets(&[Entity::Object(sol)])
        .targets(&[Entity::Object(bear)])
        .go();
    // The Bears are exiled in response.
    t.g.move_object(
        bear,
        mtg_engine::object::Zone::Exile,
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    t.resolve_all();
    assert!(t.in_hand(P0, "Sol Ring"));
    assert!(!t.in_hand(P0, "Grizzly Bears"));
    assert!(t.in_exile("Grizzly Bears"));
}
