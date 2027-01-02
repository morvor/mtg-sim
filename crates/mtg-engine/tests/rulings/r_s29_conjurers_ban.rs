//! Rulings batch S29 — Conjurer's Ban: "Choose a card name. Until your next turn, spells
//! with the chosen name can't be cast and lands with the chosen name can't be played. Draw
//! a card." The name is chosen as it resolves (CR 607.2d); the restrictions last until its
//! controller's next turn (CR 611.2a) and don't counter anything (CR 101.2).

use crate::r_s01_common::supported;
use crate::r_s02_common::{can_cast, can_play_land};
use crate::r_s04_common::add_mana;
use crate::r_s25_common::cast_new;
use mtg_engine::decision::Answer;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 casts Conjurer's Ban, naming `name` as it resolves. Returns the spell (not yet
/// resolved).
fn ban(t: &mut TestGame, name: &str) -> ObjectId {
    supported("Conjurer's Ban");
    t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
    cast_new(t, P0, "Conjurer's Ban", &[])
}

#[test]
fn it_doesnt_affect_spells_cast_in_response() {
    cr!("101.2", "607.2d", "611.2a");
    ruling!(
        "Conjurer's Ban",
        "This can't be used as a counterspell. It will have no effect on spells which were on the stack when it was cast, nor on those cast in response to it."
    );
    ruling!(
        "Conjurer's Ban",
        "Players may cast spells while Conjurer's Ban is on the stack. Only after all players pass priority does Conjurer's Ban resolve, and that's when you name a card. Once you name a card, that card can't be played in response."
    );
    let mut t = TestGame::new(2);
    ban(&mut t, "Lightning Bolt");
    // P1 responds with a Lightning Bolt: it resolves (first) and deals its damage.
    cast_new(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    // Now P1 can't cast another one, until P0's next turn.
    let bolt = t.hand(P1, "Lightning Bolt");
    t.lands(P1, "Mountain", 1);
    assert!(!can_cast(&mut t, P1, bolt, CastMethod::Normal));
    t.advance_to(P1, Step::Upkeep);
    assert!(!can_cast(&mut t, P1, bolt, CastMethod::Normal));
    t.advance_to(P0, Step::Upkeep);
    assert!(can_cast(&mut t, P1, bolt, CastMethod::Normal));
}

#[test]
fn naming_a_land_card_stops_it_from_being_played() {
    cr!("305.1", "611.2a");
    ruling!(
        "Conjurer's Ban",
        "You may name a land card to prevent it from being played."
    );
    let mut t = TestGame::new(2);
    ban(&mut t, "Forest");
    t.resolve_all();
    t.advance_to(P1, Step::PrecombatMain);
    let forest = t.hand(P1, "Forest");
    let island = t.hand(P1, "Island");
    assert!(!can_play_land(&mut t, P1, forest));
    assert!(can_play_land(&mut t, P1, island));
    // From P0's next turn on, it can be played again.
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::PrecombatMain);
    assert!(can_play_land(&mut t, P1, forest));
    // P0 can't play one either.
    let mut t = TestGame::new(2);
    ban(&mut t, "Forest");
    t.resolve_all();
    let forest = t.hand(P0, "Forest");
    assert!(!can_play_land(&mut t, P0, forest));
}

/// P1's Isochron Scepter with a card named `imprinted` exiled with it, on P1's main phase;
/// `banned` is the name P0 chooses for Conjurer's Ban. Then P1 activates the Scepter, and would
/// cast the copy at P0. The game after that.
fn scepter_under_a_ban(imprinted: &str, banned: &str) -> TestGame {
    supported("Isochron Scepter");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let card = t.hand(P1, imprinted);
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[Entity::Object(card)]);
    let scepter = t.enter(P1, "Isochron Scepter");
    t.resolve_all();
    t.set_step(P0, Step::PrecombatMain);
    ban(&mut t, banned);
    t.resolve_all();
    t.set_step(P1, Step::PrecombatMain);
    add_mana(&mut t, P1, ManaType::C, 2);
    t.answer_yes(P1, true);
    t.answer_yes(P1, true);
    t.answer_targets(P1, &[Entity::Player(P0)]);
    crate::r_s06_common::activate_containing(&mut t, P1, scepter, "copy").unwrap();
    t.resolve_all();
    t
}

/// The ruling of 2006-02-01 that "Conjurer's Ban only affects cards" is about the card's words
/// until April 2017, which stopped the named card (docs/RULING_DISCREPANCIES.md).
#[test]
fn a_copy_of_a_card_with_the_chosen_name_cant_be_cast() {
    cr!("112.1b", "601.3", "707.12", "611.2a");
    let t = scepter_under_a_ban("Lightning Bolt", "Lightning Bolt");
    assert_eq!(t.life(P0), 20, "the copy is a spell with the chosen name");
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn a_copy_of_a_card_with_another_name_can_be_cast() {
    cr!("601.3", "707.12");
    let t = scepter_under_a_ban("Lightning Bolt", "Shock");
    assert_eq!(t.life(P0), 17);
}

/// A copy an effect puts onto the stack isn't cast (CR 707.10), so nothing stops it.
#[test]
fn a_copy_that_isnt_cast_isnt_affected() {
    cr!("707.10", "601.3");
    supported("Twincast");
    supported("Vedalken Orrery");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Vedalken Orrery");
    t.set_step(P1, Step::PrecombatMain);
    let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    // P0 casts the Ban in response, as though it had flash. Once it has resolved, P1 copies the
    // Lightning Bolt, which is still on the stack.
    ban(&mut t, "Lightning Bolt");
    t.resolve();
    assert_eq!(t.g.stack, vec![bolt]);
    cast_new(&mut t, P1, "Twincast", &[Entity::Object(bolt)]);
    t.resolve_all();
    assert_eq!(t.life(P0), 14, "the Bolt and its copy");
}
