//! Rootwater Shaman (formerly hand-written; compiled by `src/oracle/patterns/enchant_qualifier.rs`).

use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn auras_with_enchant_creature_have_flash() {
    cr!("702.5a", "702.8a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rootwater Shaman");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::Upkeep);
    t.lands(P0, "Plains", 2);
    let pac = t.hand(P0, "Pacifism");
    t.cast(P0, pac).target(bear).go();
    t.resolve();
    assert_eq!(t.obj_now(pac).attached_to, Some(Entity::Object(bear)));
}

#[test]
fn a_creature_card_with_bestow_has_flash_when_its_cast_bestowed() {
    cr!("601.3b", "702.103b", "702.103d");
    // Nimbus Naiad {2}{U}, bestow {4}{U}: bestowed, it's an Aura spell with enchant creature.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rootwater Shaman");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::Upkeep);
    t.lands(P0, "Island", 5);
    let naiad = t.hand(P0, "Nimbus Naiad");
    assert!(t.cast(P0, naiad).try_go().is_err(), "a creature spell");
    let bestow = CastMethod::Keyword(KeywordKind::Bestow);
    t.cast(P0, naiad).method(bestow).target(bear).go();
    t.resolve();
    assert_eq!(t.obj_now(naiad).attached_to, Some(Entity::Object(bear)));
}

#[test]
fn other_auras_and_spells_dont() {
    cr!("117.1a", "302.1", "303.1", "702.5a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rootwater Shaman");
    let forest = t.battlefield(P0, "Forest");
    t.set_step(P1, Step::Upkeep);
    t.lands(P0, "Forest", 2);
    // Wild Growth has enchant land.
    let wg = t.hand(P0, "Wild Growth");
    assert!(t.cast(P0, wg).target(forest).try_go().is_err());
    let bear = t.hand(P0, "Grizzly Bears");
    assert!(t.cast(P0, bear).try_go().is_err());
    // P0 can cast both of them in their main phase.
    t.set_step(P0, Step::PrecombatMain);
    t.cast(P0, wg).target(forest).go();
    t.resolve();
    t.cast(P0, bear).go();
    // Without the Shaman, Pacifism can't be cast now.
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::Upkeep);
    t.lands(P0, "Plains", 2);
    let pac = t.hand(P0, "Pacifism");
    assert!(t.cast(P0, pac).target(bear).try_go().is_err());
}
