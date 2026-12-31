//! "A creature", without "card", "spell" or "source", is a permanent (CR 109.2), also as what
//! deals damage: a card channeled or cycled from a hand isn't one.

use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// The damage P1 is dealt by Twinshot Sniper's channel ability ("It deals 2 damage to any
/// target"), and P0's life afterwards, with `others` on P0's battlefield.
fn channel(others: &[&str]) -> (i32, i32) {
    let mut t = TestGame::new(2);
    for o in others {
        t.battlefield(P0, o);
    }
    t.lands(P0, "Mountain", 2);
    let sniper = t.hand(P0, "Twinshot Sniper");
    t.activate(P0, sniper, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    (20 - t.life(P1), t.life(P0))
}

#[test]
fn a_card_that_deals_damage_from_a_graveyard_is_no_creature() {
    cr!("109.2", "109.2c");
    assert_eq!(channel(&[]), (2, 20));
    // "If a creature you control would deal damage to a permanent or player, it deals double that
    // damage instead."
    assert_eq!(channel(&["Gratuitous Violence"]).0, 2);
    // "Double all damage that creature sources you control would deal."
    assert_eq!(channel(&["Absorbing Man and Titania"]).0, 4);
    // "Whenever a Sliver deals damage, its controller gains that much life", with every creature
    // card its owner has being a Sliver.
    let slivers = ["Essence Sliver", "Maskwood Nexus"];
    assert_eq!(channel(&slivers), (2, 20));
}

/// A creature that has left the battlefield is still a creature as it last existed there: the
/// source of the damage its own ability deals.
#[test]
fn a_creature_that_died_deals_damage_as_a_creature() {
    cr!("109.2", "608.2h");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Gratuitous Violence");
    let arsonist = t.battlefield(P0, "Goblin Arsonist");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_yes(P0, true);
    t.g.destroy(arsonist, None);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}
