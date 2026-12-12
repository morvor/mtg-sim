//! CR 722.3c: a prepared permanent's prepare-spell copy "remains in exile for as long as
//! the prepared permanent remains on the battlefield and has the prepared designation"
//! (an exception to 704.5e), and its controller creates a copy "as a permanent with a
//! prepare spell gains the prepared designation or phases in prepared". A phased-out
//! permanent is treated as though it doesn't exist (702.26b, 702.26d): its copy ceases to
//! exist (704.5e) and can't be cast while it's phased out; the permanent stays prepared,
//! and as it phases in during its controller's untap step (702.26a), a new copy is created.
//! (mutation-2, actions.rs review: the copy stayed in exile, castable, while the permanent
//! was phased out, and none was created as it phased in.)

use mtg_engine::designations;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Emeritus of Conflict ({1}{R} 2/2 first strike, "Whenever you cast your third spell each
/// turn, this creature becomes prepared.") // Lightning Bolt.
const EMERITUS: &str = "Emeritus of Conflict // Lightning Bolt";

#[test]
fn a_prepared_permanent_that_phases_out_loses_its_copy_and_gets_a_new_one_as_it_phases_in() {
    cr!("722.3c", "702.26a", "702.26b", "704.5e");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let emeritus = t.battlefield(P0, EMERITUS);
    designations::become_prepared(&mut t.g, emeritus);
    let copy = t.obj_now(emeritus).prepared.expect("prepared");
    assert_eq!(designations::castable_prepared_copies(&t.g, P0), vec![copy]);
    // Reality Ripple: "Target artifact, creature, or land phases out."
    t.lands(P0, "Island", 2);
    let ripple = t.hand(P0, "Reality Ripple");
    t.cast(P0, ripple).target(Entity::Object(emeritus)).go();
    t.resolve_all();
    assert!(t.obj_now(emeritus).phased_out);
    // The copy of Lightning Bolt ceased to exist: P0 can't cast it.
    assert!(!t.g.is_live(copy));
    assert!(!t.g.exile.contains(&copy));
    assert!(designations::castable_prepared_copies(&t.g, P0).is_empty());
    t.lands(P0, "Mountain", 1);
    assert!(t
        .cast(P0, copy)
        .target(Entity::Player(P1))
        .try_go()
        .is_err());
    assert_eq!(t.life(P1), 20);
    // P0's next untap step: Emeritus phases in prepared, with a new copy in exile.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert!(!t.obj_now(emeritus).phased_out);
    let again = t.obj_now(emeritus).prepared.expect("still prepared");
    assert_ne!(again, copy);
    assert!(t.g.is_live(again));
    assert_eq!(t.zone(again), Zone::Exile);
    assert_eq!(
        designations::castable_prepared_copies(&t.g, P0),
        vec![again]
    );
    // P0 casts it: Lightning Bolt deals 3 damage to P1, and Emeritus is unprepared.
    t.cast(P0, again).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert!(t.obj_now(emeritus).prepared.is_none());
}
