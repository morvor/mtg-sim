//! Tornado: "{2}{G}, Pay 3 life for each velocity counter on this enchantment: Destroy
//! target permanent and put a velocity counter on this enchantment. Activate only once
//! each turn." The life paid is three times the counters as the cost is paid (the compiler
//! once read the cost as "Pay 3 life").

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn pays_three_life_for_each_velocity_counter() {
    cr!("601.2f", "602.2b", "119.4");
    let mut t = TestGame::new(2);
    let tornado = t.battlefield(P0, "Tornado");
    t.g.objects[tornado.0 as usize]
        .counters
        .insert("velocity".into(), 2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 3);
    t.activate(P0, tornado, 0, &[Entity::Object(bear)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 14);
    assert!(!t.on_battlefield(bear));
    assert_eq!(t.counters(tornado, "velocity"), 3);
}

#[test]
fn with_no_counters_it_costs_no_life() {
    cr!("601.2f", "602.2b");
    let mut t = TestGame::new(2);
    let tornado = t.battlefield(P0, "Tornado");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 3);
    t.activate(P0, tornado, 0, &[Entity::Object(bear)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert!(!t.on_battlefield(bear));
}
