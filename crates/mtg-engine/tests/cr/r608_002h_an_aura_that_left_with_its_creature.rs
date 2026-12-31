//! CR 608.2h, 113.7a: an Aura's "when enchanted creature dies" ability uses the Aura's last
//! known information, though it can also find the card in the graveyard (CR 400.7f).

use mtg_engine::ability::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// `owner`'s `name`, which P0 controls, on a new creature of P1's, with two counters of `kind`.
fn aura(t: &mut TestGame, owner: PlayerId, name: &str, kind: &str) -> ObjectId {
    let bears = t.battlefield(P1, "Grizzly Bears");
    let aura = t.battlefield(owner, name);
    t.g.objects[aura.0 as usize].controller = P0;
    t.g.objects[aura.0 as usize].base_controller = P0;
    assert!(t.g.attach(aura, Entity::Object(bears)));
    t.g.add_counters(Entity::Object(aura), kind, 2, None);
    t.settle();
    bears
}

#[test]
fn the_counters_on_the_aura_are_those_it_had() {
    cr!("608.2h", "603.10a", "704.5m");
    let mut t = TestGame::new(2);
    let bears = aura(&mut t, P0, "Private Research", "page");
    let hand = t.g.player(P0).hand.len();
    t.g.destroy(bears, None);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Private Research"));
    assert_eq!(t.g.player(P0).hand.len(), hand + 2);
}

#[test]
fn the_aura_deals_the_damage_as_it_last_existed() {
    cr!("608.2h", "113.7a");
    // "If a red source you control would deal damage to an opponent ..., it deals that much
    // damage plus 2 instead.": P0 controlled the Aura that is now in P1's graveyard.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Torbran, Thane of Red Fell");
    let bears = aura(&mut t, P1, "Incendiary", "fuse");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.g.destroy(bears, None);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Incendiary"));
    assert_eq!(t.life(P1), 20 - 4);
}
