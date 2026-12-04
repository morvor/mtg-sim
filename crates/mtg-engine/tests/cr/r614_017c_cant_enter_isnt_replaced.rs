//! CR 614.17c, 614.17d: an event that can't happen can't be replaced (except by a
//! self-replacement effect). A creature card a "can't enter" effect keeps in a graveyard
//! (Grafdigger's Cage: "Creature cards in graveyards and libraries can't enter the
//! battlefield.") isn't exiled instead by a replacement effect that would apply to it
//! entering (Containment Priest: "If a nontoken creature would enter the battlefield and it
//! wasn't cast, exile it instead."): it stays in the graveyard. (mutation-2, actions.rs
//! `109:64`: with the check before the replacement effects reduced to the one after them,
//! Containment Priest's effect replaced the move and the card was exiled.)

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_creature_card_that_cant_enter_isnt_exiled_by_containment_priest() {
    cr!("614.17c", "614.17d");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Grafdigger's Cage");
    t.battlefield(P1, "Containment Priest");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.lands(P0, "Swamp", 1);
    // "Put target creature card from a graveyard onto the battlefield under your control."
    let reanimate = t.hand(P0, "Reanimate");
    t.cast(P0, reanimate).target(Entity::Object(bears)).go();
    t.resolve_all();
    let card = t.g.current(bears);
    assert_eq!(t.zone(card), Zone::Graveyard(P0));
    assert_eq!(card, bears, "the card never moved");
}

#[test]
fn without_the_cage_containment_priest_exiles_the_reanimated_card() {
    // The control: Containment Priest's effect does apply to this entry.
    cr!("614.1a");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Containment Priest");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.lands(P0, "Swamp", 1);
    let reanimate = t.hand(P0, "Reanimate");
    t.cast(P0, reanimate).target(Entity::Object(bears)).go();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Exile);
}
