//! Fear of Sleep Paralysis (compiled; was hand-written).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn opponents_stunned_permanents_stay_tapped_and_keep_the_counter() {
    cr!("122.1d");
    ruling!(
        "Fear of Sleep Paralysis",
        "it doesn't untap and the stun counter isn't removed"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Fear of Sleep Paralysis");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.objects[bear.0 as usize].tapped = true;
    t.g.add_counters(Entity::Object(bear), "stun", 1, None);
    t.advance_to(P1, Step::Upkeep);
    assert!(t.obj_now(bear).tapped);
    assert_eq!(t.counters(bear, "stun"), 1);
}

#[test]
fn your_own_permanents_lose_stun_counters_normally() {
    cr!("122.1d");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Fear of Sleep Paralysis");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.g.objects[bear.0 as usize].tapped = true;
    t.g.add_counters(Entity::Object(bear), "stun", 1, None);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.obj_now(bear).tapped);
    assert_eq!(t.counters(bear, "stun"), 0);
}

#[test]
fn effects_cant_remove_them_either() {
    cr!("101.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Fear of Sleep Paralysis");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.add_counters(Entity::Object(bear), "stun", 2, None);
    assert_eq!(t.g.remove_counters(Entity::Object(bear), "stun", 2), 0);
    assert_eq!(t.counters(bear, "stun"), 2);
    // P1's Vampire Hexmage: "Sacrifice this creature: Remove all counters from target
    // permanent." Only the counter that isn't a stun counter is removed.
    t.g.add_counters(Entity::Object(bear), "+1/+1", 1, None);
    let hexmage = t.battlefield(P1, "Vampire Hexmage");
    t.activate(P1, hexmage, 0, &[Entity::Object(bear)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(bear, "+1/+1"), 0);
    assert_eq!(t.counters(bear, "stun"), 2);
}

#[test]
fn eerie_taps_a_creature_and_stuns_it_which_then_stays_tapped() {
    cr!("122.1d", "603.2");
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bear)]);
    t.enter(P0, "Fear of Sleep Paralysis");
    t.resolve_all();
    assert!(t.obj_now(bear).tapped);
    assert_eq!(t.counters(bear, "stun"), 1);
    t.advance_to(P1, Step::Upkeep);
    assert!(t.obj_now(bear).tapped);
    assert_eq!(t.counters(bear, "stun"), 1);
}
