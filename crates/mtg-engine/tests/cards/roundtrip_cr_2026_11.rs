//! The renderer words the constructs of the 2026-11-06 Comprehensive Rules: assimilate
//! (CR 701.72), the deck-construction ability of CR 903.5e, and "you've faced a dilemma
//! this turn" (CR 700.17). (Rendering only: the rules are tested in
//! `tests/actions/a701_072_assimilate.rs`, `tests/cr/r903_commander_decks.rs` and
//! `tests/cr/r700_017_dilemma.rs`.)

use mtg_engine::oracle::render::compare::check_card;
use mtg_engine::testing::*;
use mtg_engine::*;

fn assert_round_trips(c: &mtg_engine::card::CardDef) {
    assert!(c.is_fully_supported(), "{:?}", c.unsupported_text());
    let r = check_card(c);
    assert!(
        r.pass,
        "{} doesn't round-trip:\n  oracle: {:?}\n  rendered: {:?}\n  gaps: {:?}",
        c.name, r.unmatched_oracle, r.unmatched_rendered, r.gaps
    );
}

#[test]
fn assimilate_round_trips() {
    assert_round_trips(&card("Borg Queen, Perfection Manifest"));
}

#[test]
fn a_deck_with_this_commander_can_have_round_trips() {
    assert_round_trips(&card("Seluma, Light of Aysen"));
    assert_round_trips(&card("The Everforger"));
}

#[test]
fn faced_a_dilemma_this_turn_round_trips() {
    // No card has the condition yet.
    for text in [
        "At the beginning of your end step, if you've faced a dilemma this turn, draw a card.",
        "At the beginning of your end step, if you haven't faced a dilemma this turn, draw a card.",
    ] {
        assert_round_trips(&crate::basic_effects_common::oracle_card(
            "Dilemma Reader",
            "Enchantment",
            text,
        ));
    }
}
