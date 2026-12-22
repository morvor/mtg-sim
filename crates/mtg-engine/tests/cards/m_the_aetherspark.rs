//! The Aetherspark (compiled; was hand-written): `GameRule::CantBeAttacked` with the
//! condition "as long as ~ is attached to a creature".

use mtg_engine::combat::attack_targets;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn cant_be_attacked_while_attached_to_a_creature() {
    cr!("508.1b", "506.3c");
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P1, "The Aetherspark");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(attack_targets(&t.g).contains(&Entity::Object(spark)));
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.attach(spark, Entity::Object(bear));
    t.g.recompute();
    assert!(!attack_targets(&t.g).contains(&Entity::Object(spark)));
}

#[test]
fn gains_loyalty_from_the_equipped_creatures_combat_damage() {
    cr!("510.2");
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P0, "The Aetherspark");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(spark, Entity::Object(bear));
    t.g.recompute();
    let before = t.counters(spark, "loyalty");
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.counters(spark, "loyalty"), before + 2);
}

#[test]
fn can_be_attacked_again_once_unattached() {
    cr!("508.1b", "506.3c", "704.5n");
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P1, "The Aetherspark");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.attach(spark, Entity::Object(bear));
    t.g.recompute();
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(!attack_targets(&t.g).contains(&Entity::Object(spark)));
    t.g.destroy(bear, None);
    t.settle();
    t.g.recompute();
    assert!(attack_targets(&t.g).contains(&Entity::Object(spark)));
}

#[test]
fn plus_one_attaches_it_and_minus_ten_adds_ten_mana() {
    cr!("606.3", "701.3a");
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P0, "The Aetherspark");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let before = t.counters(spark, "loyalty");
    t.activate(P0, spark, 0, &[Entity::Object(bear)]).unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(spark).attached_to, Some(Entity::Object(bear)));
    assert_eq!(t.counters(bear, "+1/+1"), 1);
    assert_eq!(t.counters(spark, "loyalty"), before + 1);
    // Next turn, with ten loyalty: ten mana of one color.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let spark = t.g.current(spark);
    t.g.objects[spark.0 as usize]
        .counters
        .insert("loyalty".into(), 10);
    t.activate(P0, spark, 2, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 10);
}
