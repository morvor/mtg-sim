//! Bomb Squad (formerly hand-written; compiled by `src/oracle/patterns/state_of_objects.rs`, `TriggerCond::StateOf`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn a_creature_with_four_fuse_counters_is_destroyed_and_deals_4_to_its_controller() {
    cr!("603.8");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    let giant = t.battlefield(P1, "Craw Wurm");
    t.g.add_counters(Entity::Object(giant), "fuse", 4, None);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert_eq!(t.life(P1), 16);
}

#[test]
fn three_counters_do_nothing() {
    cr!("603.8");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    let giant = t.battlefield(P1, "Craw Wurm");
    t.g.add_counters(Entity::Object(giant), "fuse", 3, None);
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    assert_eq!(t.life(P1), 20);
}

#[test]
fn each_bomb_squad_triggers() {
    cr!("603.8");
    ruling!(
        "Bomb Squad",
        "both Bomb Squad abilities will trigger causing 4 damage each"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    t.battlefield(P0, "Bomb Squad");
    let giant = t.battlefield(P1, "Craw Wurm");
    t.g.add_counters(Entity::Object(giant), "fuse", 4, None);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert_eq!(t.life(P1), 12);
}

#[test]
fn regeneration_doesnt_stop_the_damage() {
    cr!("701.19a");
    ruling!(
        "Bomb Squad",
        "the fuse counters are still removed and the four damage is still dealt"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    let troll = t.battlefield(P1, "River Boa");
    t.lands(P1, "Forest", 1);
    t.g.add_counters(Entity::Object(troll), "fuse", 4, None);
    t.settle();
    // P1 regenerates the Boa in response.
    t.activate(P1, troll, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(troll));
    assert_eq!(t.counters(troll, "fuse"), 0);
    assert_eq!(t.life(P1), 16);
}

#[test]
fn it_triggers_once_for_each_creature_and_not_again_while_on_the_stack() {
    cr!("603.8");
    interp!("state-trigger-for-each-object");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(Entity::Object(wurm), "fuse", 4, None);
    t.g.add_counters(Entity::Object(bears), "fuse", 5, None);
    t.settle();
    assert_eq!(t.stack_len(), 2, "one for each creature");
    // Another counter while the abilities wait: no new trigger.
    t.g.add_counters(Entity::Object(wurm), "fuse", 1, None);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.life(P0), 16);
}

#[test]
fn it_puts_fuse_counters_and_they_grow_each_upkeep() {
    cr!("602.2", "503.1a");
    let mut t = TestGame::new(2);
    let squad = t.battlefield(P0, "Bomb Squad");
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.activate(P0, squad, 0, &[Entity::Object(wurm)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(wurm, "fuse"), 1);
    // At the beginning of P0's upkeep: one more on each creature with a fuse counter.
    t.set_step(P1, mtg_engine::turn::Step::End);
    t.advance_to(P0, mtg_engine::turn::Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(wurm, "fuse"), 2);
}
