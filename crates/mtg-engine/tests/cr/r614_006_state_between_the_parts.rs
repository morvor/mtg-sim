//! What one effect does instead of an event ("exile that card and create a ... token") is part
//! of one modified event (CR 614.6). Whether its parts follow each other, so that there's a
//! game state between them, shows only to a state trigger (603.8) and to the return of what
//! was exiled "until" something leaves (610.3). The CR doesn't say, and official texts differ:
//! register entry `state-between-the-parts-of-one-modified-event` (provisional). These tests
//! pin what the engine does now: no state between the parts.
//! (Between two events there is one: `r610_003_state_before_the_return.rs`.)

use crate::r614_audit_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

/// P1's Banisher Priest enters and exiles P0's `held`.
fn priest_exiles(t: &mut TestGame, held: &str) -> ObjectId {
    supported("Banisher Priest");
    supported(held);
    let target = t.battlefield(P0, held);
    t.answer_targets(P1, &[obj(target)]);
    let priest = t.enter(P1, "Banisher Priest");
    t.resolve_all();
    assert_eq!(t.zone(target), Zone::Exile);
    priest
}

/// Day of Judgment destroys Kalitas ("If a nontoken creature an opponent controls would die,
/// instead exile that card and create a 2/2 black Zombie creature token.") and an opponent's
/// Grizzly Bears, the last creatures. Porphyry Nodes: "When there are no creatures on the
/// battlefield, sacrifice this enchantment." If the Zombie came after the exile and the
/// deaths, Nodes would trigger.
#[test]
fn porphyry_nodes_sees_no_moment_between_kalitass_exile_and_the_zombie() {
    cr!("614.6", "603.8");
    interp!("state-between-the-parts-of-one-modified-event");
    supported("Kalitas, Traitor of Ghet");
    supported("Porphyry Nodes");
    let mut t = TestGame::new(2);
    let nodes = t.battlefield(P1, "Porphyry Nodes");
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    t.battlefield(P1, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Day of Judgment", &[]);
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(t.named_on_battlefield("Zombie Token").len(), 1);
    assert!(t.on_battlefield(nodes), "{}", t.dump_log());
}

/// Banisher Priest, holding Soul Warden ("Whenever another creature enters, you gain 1
/// life."), is exiled for Kalitas. If the Warden came back immediately after the exile and
/// before the Zombie, it would see the Zombie enter.
#[test]
fn a_card_held_until_a_creature_leaves_is_back_after_kalitass_zombie() {
    cr!("614.6", "610.3");
    interp!("state-between-the-parts-of-one-modified-event");
    supported("Kalitas, Traitor of Ghet");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    let priest = priest_exiles(&mut t, "Soul Warden");
    let life = t.life(P0);
    cast_resolve(&mut t, P0, "Murder", &[obj(priest)]);
    t.resolve_all();
    assert_eq!(t.zone(priest), Zone::Exile);
    assert_eq!(t.named_on_battlefield("Zombie Token").len(), 1);
    assert_eq!(t.named_on_battlefield("Soul Warden").len(), 1);
    assert_eq!(t.life(P0), life, "{}", t.dump_log());
}

/// The same with Rampaging Ferocidon ("Players can't gain life.") held and The Darkness
/// Crystal's "instead exile it and you gain 2 life": the Ferocidon is back only once the life
/// is gained. (Its own trigger, "Whenever another creature enters, this creature deals 1
/// damage to that creature's controller.", sees nothing enter.)
#[test]
fn a_ferocidon_held_by_the_exiled_creature_is_back_after_the_life_is_gained() {
    cr!("614.6", "610.3", "614.17a");
    interp!("state-between-the-parts-of-one-modified-event");
    supported("The Darkness Crystal");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Darkness Crystal");
    let priest = priest_exiles(&mut t, "Rampaging Ferocidon");
    let life = t.life(P0);
    cast_resolve(&mut t, P0, "Murder", &[obj(priest)]);
    t.resolve_all();
    assert_eq!(t.zone(priest), Zone::Exile);
    assert_eq!(t.named_on_battlefield("Rampaging Ferocidon").len(), 1);
    assert_eq!(t.life(P0), life + 2, "{}", t.dump_log());
}

/// Mycoloth devours the last creature: sacrificing it and Mycoloth's entering are one event
/// (614.1c, 614.13), and Porphyry Nodes sees no moment without a creature.
#[test]
fn porphyry_nodes_sees_no_moment_between_the_devoured_creature_and_mycoloth() {
    cr!("614.6", "603.8", "702.82a");
    interp!("state-between-the-parts-of-one-modified-event");
    supported("Mycoloth");
    supported("Porphyry Nodes");
    let mut t = TestGame::new(2);
    let nodes = t.battlefield(P1, "Porphyry Nodes");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[obj(bears)]);
    cast_resolve(&mut t, P0, "Mycoloth", &[]);
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    assert_eq!(t.named_on_battlefield("Mycoloth").len(), 1);
    assert!(t.on_battlefield(nodes), "{}", t.dump_log());
}
