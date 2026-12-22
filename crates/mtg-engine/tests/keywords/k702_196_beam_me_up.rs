//! CR 702.196 Beam me up (`src/kw/beam_me_up.rs`). Open Communications and Marooned are
//! legal in no format yet, so they stay unsupported in the card pool (docs/DEFERRED.md),
//! but `TestGame` plays them.

use mtg_engine::ability::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const BEAM: CastMethod = CastMethod::Keyword(KeywordKind::BeamMeUp);
/// Open Communications ({U} sorcery): "Draw a card. Beam me up {2}{U}".
const OPEN: &str = "Open Communications";

fn supported(name: &str) {
    let d = mtg_engine::card::card(name);
    assert!(d.is_fully_supported(), "{name}: {:?}", d.unsupported_text());
}

#[test]
fn cast_from_the_graveyard_returning_a_creature_then_exiled() {
    cr!("702.196", "702.196a");
    supported(OPEN);
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let oc = t.graveyard(P0, OPEN);
    let hand = t.hand_size(P0);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.cast(P0, oc).method(BEAM).go();
    // Grizzly Bears was returned to its owner's hand as part of the cost.
    assert!(t.in_hand(P0, "Grizzly Bears"));
    t.resolve_all();
    // The Bears and the drawn card.
    assert_eq!(t.hand_size(P0), hand + 2);
    assert!(t.in_exile(OPEN));
    assert!(!t.in_graveyard(P0, OPEN));
    // {2}{U} was paid.
    assert!(t
        .g
        .permanents()
        .filter(|o| o.name() == "Island")
        .all(|o| o.tapped));
}

#[test]
fn beam_me_up_needs_a_creature_to_return_and_works_only_from_the_graveyard() {
    cr!("702.196a");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 3);
    let oc = t.graveyard(P0, OPEN);
    // No creature to return: it can't be cast this way.
    assert!(t.cast(P0, oc).method(BEAM).try_go().is_err());
    // Cast normally from a hand, it's put into the graveyard as it resolves.
    let oc = t.hand(P0, OPEN);
    t.battlefield(P0, "Grizzly Bears");
    assert!(t.cast(P0, oc).method(BEAM).try_go().is_err());
    let oc = t.g.current(oc);
    t.cast(P0, oc).go();
    t.resolve_all();
    assert_eq!(t.g.find_in_zone(Zone::Graveyard(P0), OPEN).len(), 2);
}

#[test]
fn a_creature_that_cant_be_beamed_up_cant_pay_the_cost() {
    cr!("702.196b");
    // Marooned (Aura): "Enchanted permanent doesn't untap during its controller's untap
    // step and can't be beamed up."
    supported("Marooned");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let marooned = t.battlefield(P1, "Marooned");
    t.attach(marooned, Entity::Object(bears));
    t.g.recompute();
    assert!(mtg_engine::prohibitions::object_cant(
        &t.g,
        bears,
        ObjectAction::BeamedUp
    ));
    let oc = t.graveyard(P0, OPEN);
    assert!(t.cast(P0, oc).method(BEAM).try_go().is_err());
    // Another creature can be returned.
    let giant = t.battlefield(P0, "Hill Giant");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    let oc = t.g.current(oc);
    t.cast(P0, oc).method(BEAM).go();
    assert!(t.in_hand(P0, "Hill Giant"));
    assert!(!t.in_hand(P0, "Grizzly Bears"));
    assert!(t.on_battlefield(bears));
    assert!(!t.on_battlefield(giant));
}

#[test]
fn a_beamed_up_spell_countered_or_fizzled_is_exiled() {
    // CR 702.196a: "If the beam me up cost was paid, exile this card instead of putting it
    // anywhere else any time it would leave the stack": countered, or removed from the stack
    // as it resolves with every target illegal (CR 608.2b), it's exiled.
    cr!("702.196a", "608.2b");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 3);
    t.battlefield(P0, "Grizzly Bears");
    let oc = t.graveyard(P0, OPEN);
    let spell = t.cast(P0, oc).method(BEAM).go();
    assert!(t.g.counter(spell, None));
    t.settle();
    assert!(t.in_exile(OPEN));
    assert!(!t.in_graveyard(P0, OPEN));
    // A targeted one whose target is gone.
    let shot = crate::common_k702_178_195::custom_card(
        "Beam Shot",
        "{R}",
        "Sorcery",
        None,
        "Beam Shot deals 2 damage to target creature.\nBeam me up {2}{R}",
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 3);
    t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let shot = t.custom(P0, shot, Zone::Graveyard(P0));
    t.cast(P0, shot).method(BEAM).target(giant).go();
    t.g.move_object(
        giant,
        Zone::Hand(P1),
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    t.resolve_all();
    assert!(t.in_exile("Beam Shot"));
    assert!(!t.in_graveyard(P0, "Beam Shot"));
}
