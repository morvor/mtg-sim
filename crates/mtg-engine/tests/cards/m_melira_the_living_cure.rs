//! Melira, the Living Cure (formerly hand-written; compiled by `src/oracle/patterns/poison_counter_limit.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn one_poison_counter_then_no_more_this_turn() {
    cr!("614.1a");
    ruling!(
        "Melira, the Living Cure",
        "additional events that would put poison counters on a player don't happen"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Melira, the Living Cure");
    t.g.add_counters(Entity::Player(P0), "poison", 3, None);
    assert_eq!(t.g.player(P0).poison(), 1);
    t.g.add_counters(Entity::Player(P0), "poison", 2, None);
    assert_eq!(t.g.player(P0).poison(), 1);
    // Opponents aren't affected.
    t.g.add_counters(Entity::Player(P1), "poison", 3, None);
    assert_eq!(t.g.player(P1).poison(), 3);
}

#[test]
fn exiling_it_returns_the_target_when_it_dies_this_turn() {
    cr!("603.7", "514.2");
    // Melira is exiled, with the Bears as the target.
    let exiled = || {
        let mut t = TestGame::new(2);
        let melira = t.battlefield(P0, "Melira, the Living Cure");
        let bear = t.battlefield(P0, "Grizzly Bears");
        t.activate(P0, melira, 0, &[Entity::Object(bear)]).unwrap();
        t.resolve_all();
        assert!(t.in_exile("Melira, the Living Cure"));
        (t, bear)
    };
    let (mut t, bear) = exiled();
    t.g.destroy(bear, None);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    t.resolve_all();
    let back = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(back.len(), 1);
    assert_ne!(back[0], bear);
    // Dying next turn, they stay in the graveyard.
    let (mut t, bear) = exiled();
    t.advance_to(P1, Step::Upkeep);
    t.g.destroy(bear, None);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
}
